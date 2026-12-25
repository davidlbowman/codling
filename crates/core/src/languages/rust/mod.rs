mod names;

use super::Reach;
use super::rules::{
    ImportStyle, Rules, as_written, grammar_says, no_cycles, no_field, no_renamed_imports,
};
use super::syntax::{bytes, has_child, is_comment, own_name, text};
use tree_sitter::Node;

pub(super) const RULES: Rules = Rules {
    extensions: &["rs"],
    manifests: &["Cargo.toml"],
    generated_names: &[],
    test_paths: &[],
    grammar: || tree_sitter_rust::LANGUAGE.into(),
    before_parsing: as_written,
    is_function,
    decisions: &[
        "if_expression",
        "while_expression",
        "for_expression",
        "match_arm",
    ],
    operators: &["&&", "||"],
    operator_parents: &["binary_expression", "let_chain"],
    nesting: &[
        "while_expression",
        "for_expression",
        "loop_expression",
        "match_expression",
    ],
    nesting_unless_in: Some(("if_expression", "else_clause")),
    function_name: own_name,
    scope_field,
    assigned_field: no_field,
    is_test,
    underscore_is_private: false,
    reach,
    is_shared_name: grammar_says,
    import_kinds: &["use_declaration"],
    renamed_imports: no_renamed_imports,
    library: &["rust"],
    names: Some(names::NAMES),
    // Modules in one crate are compiled together.
    imports: no_cycles,
    import_style: ImportStyle::Path,
};

fn is_function(node: Node) -> bool {
    node.kind() == "function_item"
}

fn scope_field(kind: &str) -> Option<&'static str> {
    match kind {
        "impl_item" => Some("type"),
        "trait_item" => Some("name"),
        _ => None,
    }
}

/// Unit tests sit next to the code, under `#[cfg(test)]`.
fn is_test(function: Node, ancestors: &[Node], source: &[u8]) -> bool {
    let modules = ancestors.iter().filter(|n| n.kind() == "mod_item");
    std::iter::once(&function)
        .chain(modules)
        .flat_map(|node| attributes(*node))
        .any(|attribute| {
            let attribute = String::from_utf8_lossy(bytes(attribute, source));
            attribute.contains("test") && !attribute.contains("not(test")
        })
}

/// Attributes that only make a promise about a function.
const PROMISES: [&str; 5] = [
    "#[never_panics]",
    "#[total]",
    "#[partial]",
    "#[inline]",
    "#[must_use]",
];

fn reach(node: Node, _: &str, ancestors: &[Node], source: &[u8]) -> Reach {
    let called_from_outside = ancestors.iter().any(|n| match n.kind() {
        "trait_item" | "foreign_mod_item" => true,
        "impl_item" => n.child_by_field_name("trait").is_some(),
        _ => false,
    });
    if called_from_outside || attributes(node).any(|a| !PROMISES.contains(&text(a, source))) {
        Reach::Hidden
    } else {
        Reach::private_if(!has_child(node, "visibility_modifier"))
    }
}

/// Attributes above an item, closest first.
fn attributes(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling)
        .take_while(|n| n.kind() == "attribute_item" || is_comment(*n))
        .filter(|n| n.kind() == "attribute_item")
}
