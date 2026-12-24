//! What to call a function, even when its author did not name it.

use super::Language;
use super::syntax::text_lossy;
use tree_sitter::Node;

pub(super) const ANONYMOUS: &str = "<anonymous>";

/// Longer callees say little about the function passed to them.
const LONGEST_CALLEE: usize = 40;

/// The name without its class.
pub(super) fn short_name(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The class, impl or trait whose methods are named after it.
pub(super) fn scope_name(node: Node, source: &[u8]) -> Option<String> {
    let field = match node.kind() {
        "impl_item" => "type",
        "trait_item"
        | "class_declaration"
        | "abstract_class_declaration"
        | "class"
        | "class_definition"
        | "record_declaration"
        | "struct_declaration"
        | "interface_declaration" => "name",
        _ => return None,
    };
    let name = node.child_by_field_name(field)?;
    // Drop generic arguments: `Foo<T>` is just `Foo`.
    let name = name.child_by_field_name("type").unwrap_or(name);
    Some(text_lossy(name, source))
}

pub(super) fn function_name(
    node: Node,
    ancestors: &[Node],
    scope: Option<&str>,
    language: Language,
    source: &[u8],
) -> String {
    let own = match node.child_by_field_name("name") {
        // `get` and `set` go by the name of their property.
        Some(name) if node.kind() != "accessor_declaration" => text_lossy(name, source),
        _ => borrowed_name(ancestors, language, source),
    };
    match go_receiver(node, source).as_deref().or(scope) {
        Some(scope) => format!("{scope}.{own}"),
        None => own,
    }
}

/// `Server` for `func (s *Server[T]) Handle()`.
fn go_receiver(node: Node, source: &[u8]) -> Option<String> {
    let receiver = node.child_by_field_name("receiver")?.named_child(0)?;
    let name = text_lossy(receiver.child_by_field_name("type")?, source);
    let name = name.trim_start_matches('*');
    Some(name.split('[').next().unwrap_or(name).to_string())
}

/// Names an anonymous function after what it is assigned to, as in
/// `const load = wrap(() => { .. })`, or else after the call it is passed to.
fn borrowed_name(ancestors: &[Node], language: Language, source: &[u8]) -> String {
    let mut callee = None;
    for node in ancestors.iter().rev() {
        let field = match node.kind() {
            "variable_declarator" | "public_field_definition" | "property_declaration" => "name",
            "field_definition" => "property",
            "pair" => "key",
            "assignment_expression" => "left",
            "call_expression" => {
                let function = node.child_by_field_name("function");
                callee = callee.or(function.map(|f| text_lossy(f, source)));
                continue;
            }
            "class_body" | "program" => break,
            _ if language.is_function(*node) => break,
            _ => continue,
        };
        if let Some(name) = node.child_by_field_name(field) {
            return text_lossy(name, source);
        }
    }
    match callee {
        Some(callee) if callee.len() <= LONGEST_CALLEE && !callee.contains(['\n', '(']) => {
            format!("{callee} callback")
        }
        _ => ANONYMOUS.to_string(),
    }
}
