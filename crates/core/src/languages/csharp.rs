use super::Reach;
use super::rules::{ImportStyle, Rules, as_written, never_a_test, no_cycles, no_renamed_imports};
use super::syntax::{children, has_child, own_name, text};
use tree_sitter::Node;

pub(super) const RULES: Rules = Rules {
    extensions: &["cs"],
    manifests: &[".csproj"],
    generated_names: &[".g.cs", ".Designer.cs"],
    test_paths: &["Tests.cs", ".Tests/"],
    grammar: || tree_sitter_c_sharp::LANGUAGE.into(),
    before_parsing: as_written,
    is_function,
    decisions: &[
        "if_statement",
        "for_statement",
        "foreach_statement",
        "while_statement",
        "do_statement",
        "switch_section",
        "switch_expression_arm",
        "catch_clause",
        "conditional_expression",
    ],
    operators: &["&&", "||", "??"],
    operator_parents: &["binary_expression"],
    nesting: &[
        "for_statement",
        "foreach_statement",
        "while_statement",
        "do_statement",
        "switch_statement",
        "switch_expression",
        "try_statement",
    ],
    nesting_unless_in: Some(("if_statement", "if_statement")),
    function_name,
    scope_field,
    assigned_field,
    is_test: never_a_test,
    underscore_is_private: false,
    reach,
    is_shared_name,
    import_kinds: &["using_directive"],
    renamed_imports: no_renamed_imports,
    library: &[],
    names: None,
    imports: no_cycles,
    import_style: ImportStyle::Path,
};

/// Interfaces and `{ get; set; }` only declare.
fn is_function(node: Node) -> bool {
    matches!(
        node.kind(),
        "method_declaration"
            | "constructor_declaration"
            | "destructor_declaration"
            | "operator_declaration"
            | "conversion_operator_declaration"
            | "local_function_statement"
            | "accessor_declaration"
    ) && node.child_by_field_name("body").is_some()
}

/// `get` and `set` go by the name of their property.
fn function_name(node: Node, source: &[u8]) -> Option<String> {
    (node.kind() != "accessor_declaration").then(|| own_name(node, source))?
}

fn assigned_field(kind: &str) -> Option<&'static str> {
    (kind == "property_declaration").then_some("name")
}

fn scope_field(kind: &str) -> Option<&'static str> {
    matches!(
        kind,
        "class_declaration" | "record_declaration" | "struct_declaration" | "interface_declaration"
    )
    .then_some("name")
}

/// C# has one kind of name, so its place says whether it is a field or a type.
fn is_shared_name(name: Node, parent: &Node) -> bool {
    let is_local = matches!(parent.kind(), "variable_declarator" | "parameter");
    let is_field = |field| parent.child_by_field_name(field) == Some(name);
    !is_local && (is_field("name") || is_field("type"))
}

fn reach(node: Node, _: &str, ancestors: &[Node], source: &[u8]) -> Reach {
    if node.kind() == "local_function_statement" {
        return Reach::Private;
    }
    let modifiers: Vec<&str> = children(node)
        .into_iter()
        .filter(|c| c.kind() == "modifier")
        .map(|c| text(c, source))
        .collect();
    let has = |wanted: &[&str]| modifiers.iter().any(|m| wanted.contains(m));
    // Attributes, interfaces, base classes and generators can all call it.
    let called_from_outside = node.kind() != "method_declaration"
        || has_child(node, "attribute_list")
        || has_child(node, "explicit_interface_specifier")
        || has(&["override", "extern", "partial"])
        || ancestors
            .iter()
            .any(|n| n.kind() == "interface_declaration");
    if called_from_outside {
        Reach::Hidden
    } else {
        Reach::private_if(!has(&["public", "internal", "protected"]))
    }
}
