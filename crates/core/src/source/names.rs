//! What to call a function, even when its author did not name it.

use crate::languages::{Rules, text_lossy};
use tree_sitter::Node;

pub(super) const ANONYMOUS: &str = "<anonymous>";

/// Longer callees say little about the function passed to them.
const LONGEST_CALLEE: usize = 40;

/// The name without its class.
pub(super) fn short_name(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// The class, impl or trait whose methods are named after it.
pub(super) fn scope_name(node: Node, rules: &Rules, source: &[u8]) -> Option<String> {
    let name = node.child_by_field_name((rules.scope_field)(node.kind())?)?;
    // Drop generic arguments: `Foo<T>` is just `Foo`.
    let name = name.child_by_field_name("type").unwrap_or(name);
    Some(text_lossy(name, source))
}

pub(super) fn function_name(
    node: Node,
    ancestors: &[Node],
    scope: Option<&str>,
    rules: &Rules,
    source: &[u8],
) -> String {
    let own = (rules.function_name)(node, source);
    let own = own.unwrap_or_else(|| borrowed_name(ancestors, rules, source));
    match scope {
        Some(scope) => format!("{scope}.{own}"),
        None => own,
    }
}

/// Names an anonymous function after what it is assigned to, as in
/// `const load = wrap(() => { .. })`, or else after the call it is passed to.
fn borrowed_name(ancestors: &[Node], rules: &Rules, source: &[u8]) -> String {
    let mut callee = None;
    for node in ancestors.iter().rev() {
        let name = (rules.assigned_field)(node.kind()).and_then(|f| node.child_by_field_name(f));
        if let Some(name) = name {
            return text_lossy(name, source);
        }
        match node.kind() {
            "call_expression" => {
                let function = node.child_by_field_name("function");
                callee = callee.or_else(|| function.map(|f| text_lossy(f, source)));
            }
            "class_body" | "program" => break,
            _ if (rules.is_function)(*node) => break,
            _ => {}
        }
    }
    match callee {
        Some(callee) if callee.len() <= LONGEST_CALLEE && !callee.contains(['\n', '(']) => {
            format!("{callee} callback")
        }
        _ => ANONYMOUS.to_string(),
    }
}
