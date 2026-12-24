//! Small helpers for reading syntax trees.

use tree_sitter::Node;

pub(crate) fn bytes<'a>(node: Node, source: &'a [u8]) -> &'a [u8] {
    &source[node.byte_range()]
}

/// The node's source, or nothing if it is not valid UTF-8.
pub(crate) fn text<'a>(node: Node, source: &'a [u8]) -> &'a str {
    std::str::from_utf8(bytes(node, source)).unwrap_or("")
}

pub(crate) fn text_lossy(node: Node, source: &[u8]) -> String {
    String::from_utf8_lossy(bytes(node, source)).into_owned()
}

/// Counting from 1.
pub(crate) fn first_line(node: Node) -> usize {
    node.start_position().row + 1
}

pub(super) fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.children(&mut node.walk()).collect()
}

pub(super) fn has_child(node: Node, kind: &str) -> bool {
    children(node).iter().any(|c| c.kind() == kind)
}

pub(crate) fn is_comment(node: Node) -> bool {
    node.kind().contains("comment")
}

pub(super) fn own_name(node: Node, source: &[u8]) -> Option<String> {
    Some(text_lossy(node.child_by_field_name("name")?, source))
}
