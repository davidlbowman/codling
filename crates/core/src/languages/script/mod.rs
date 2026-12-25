//! JavaScript and TypeScript.

mod imports;

use super::Reach;
use super::rules::{ImportStyle, Rules, as_written, grammar_says, never_a_test};
use super::syntax::own_name;
use imports::{imports, renamed_imports};
use tree_sitter::Node;

pub(super) const JAVASCRIPT: Rules = Rules {
    extensions: &["js", "jsx", "mjs", "cjs"],
    manifests: &["package.json"],
    generated_names: &[".min.js"],
    test_paths: &[],
    grammar: || tree_sitter_javascript::LANGUAGE.into(),
    before_parsing: as_written,
    is_function,
    decisions: &[
        "if_statement",
        "for_statement",
        "for_in_statement",
        "while_statement",
        "do_statement",
        "switch_case",
        "catch_clause",
        "ternary_expression",
    ],
    operators: &["&&", "||", "??"],
    operator_parents: &["binary_expression"],
    nesting: &[
        "for_statement",
        "for_in_statement",
        "while_statement",
        "do_statement",
        "switch_statement",
        "try_statement",
    ],
    nesting_unless_in: Some(("if_statement", "else_clause")),
    function_name: own_name,
    scope_field,
    assigned_field,
    is_test: never_a_test,
    underscore_is_private: false,
    reach,
    is_shared_name: grammar_says,
    import_kinds: &["import_statement"],
    renamed_imports,
    library: &[],
    names: None,
    imports: |root, source| imports(root, false, source),
    import_style: ImportStyle::Path,
};

pub(super) const TYPESCRIPT: Rules = Rules {
    extensions: &["ts", "mts", "cts"],
    grammar: || tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
    imports: |root, source| imports(root, true, source),
    library: &["typescript"],
    ..JAVASCRIPT
};

pub(super) const TSX: Rules = Rules {
    extensions: &["tsx"],
    grammar: || tree_sitter_typescript::LANGUAGE_TSX.into(),
    library: &["react", "typescript"],
    ..TYPESCRIPT
};

fn is_function(node: Node) -> bool {
    match node.kind() {
        "function_declaration"
        | "generator_function_declaration"
        | "function_expression"
        | "generator_function"
        | "method_definition" => true,
        "arrow_function" => node
            .child_by_field_name("body")
            .is_some_and(|b| b.kind() == "statement_block"),
        _ => false,
    }
}

fn scope_field(kind: &str) -> Option<&'static str> {
    matches!(
        kind,
        "class_declaration" | "abstract_class_declaration" | "class" | "interface_declaration"
    )
    .then_some("name")
}

/// As in `const load = wrap(() => { .. })`.
fn assigned_field(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "variable_declarator" | "public_field_definition" => "name",
        "field_definition" => "property",
        "pair" => "key",
        "assignment_expression" => "left",
        _ => return None,
    })
}

fn reach(node: Node, name: &str, ancestors: &[Node], _: &[u8]) -> Reach {
    let above = |levels: usize| ancestors.iter().rev().nth(levels).map_or("", |n| n.kind());
    match node.kind() {
        "function_declaration" | "generator_function_declaration" => {
            Reach::private_if(above(0) != "export_statement")
        }
        "method_definition" if name.starts_with('#') => Reach::Private,
        // `const a = () => {}` sits in a declaration, which may be exported.
        _ if above(0) == "variable_declarator" => Reach::private_if(above(2) != "export_statement"),
        _ => Reach::Hidden,
    }
}
