use super::Reach;
use super::rules::{
    ImportStyle, Rules, as_written, grammar_says, never_a_test, no_cycles, no_field,
    no_renamed_imports,
};
use super::syntax::{own_name, text_lossy};
use tree_sitter::Node;

pub(super) const RULES: Rules = Rules {
    extensions: &["go"],
    manifests: &["go.mod"],
    generated_names: &[],
    test_paths: &[],
    grammar: || tree_sitter_go::LANGUAGE.into(),
    before_parsing: as_written,
    is_function,
    decisions: &[
        "if_statement",
        "for_statement",
        "expression_case",
        "type_case",
        "communication_case",
    ],
    operators: &["&&", "||"],
    operator_parents: &["binary_expression"],
    nesting: &[
        "for_statement",
        "expression_switch_statement",
        "type_switch_statement",
        "select_statement",
    ],
    nesting_unless_in: Some(("if_statement", "if_statement")),
    function_name,
    scope_field: no_field,
    assigned_field: no_field,
    is_test: never_a_test,
    underscore_is_private: false,
    reach,
    is_shared_name: grammar_says,
    import_kinds: &["import_declaration"],
    renamed_imports: no_renamed_imports,
    library: &[],
    names: None,
    // Go forbids import cycles.
    imports: no_cycles,
    import_style: ImportStyle::Path,
};

fn is_function(node: Node) -> bool {
    matches!(node.kind(), "function_declaration" | "method_declaration")
}

/// `Server.Handle` for `func (s *Server[T]) Handle()`.
fn function_name(node: Node, source: &[u8]) -> Option<String> {
    let name = own_name(node, source)?;
    Some(match receiver(node, source) {
        Some(receiver) => format!("{receiver}.{name}"),
        None => name,
    })
}

fn receiver(node: Node, source: &[u8]) -> Option<String> {
    let receiver = node.child_by_field_name("receiver")?.named_child(0)?;
    let name = text_lossy(receiver.child_by_field_name("type")?, source);
    let name = name.trim_start_matches('*');
    Some(name.split('[').next().unwrap_or(name).to_string())
}

fn reach(_: Node, name: &str, _: &[Node], _: &[u8]) -> Reach {
    if name == "init" {
        return Reach::Hidden;
    }
    Reach::private_if(name.starts_with(|c: char| !c.is_uppercase()))
}
