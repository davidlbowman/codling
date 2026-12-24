//! Small helpers for reading syntax trees.

use tree_sitter::Node;

pub(super) fn bytes<'a>(node: Node, source: &'a [u8]) -> &'a [u8] {
    &source[node.byte_range()]
}

/// The node's source, or nothing if it is not valid UTF-8.
pub(super) fn text<'a>(node: Node, source: &'a [u8]) -> &'a str {
    std::str::from_utf8(bytes(node, source)).unwrap_or("")
}

pub(super) fn text_lossy(node: Node, source: &[u8]) -> String {
    String::from_utf8_lossy(bytes(node, source)).into_owned()
}

/// Counting from 1.
pub(super) fn first_line(node: Node) -> usize {
    node.start_position().row + 1
}

pub(super) fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.children(&mut node.walk()).collect()
}

pub(super) fn has_child(node: Node, kind: &str) -> bool {
    children(node).iter().any(|c| c.kind() == kind)
}

pub(super) fn is_comment(node: Node) -> bool {
    node.kind().contains("comment")
}

/// Rust attributes above an item, closest first.
pub(super) fn attributes(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling)
        .take_while(|n| n.kind() == "attribute_item" || is_comment(*n))
        .filter(|n| n.kind() == "attribute_item")
}
