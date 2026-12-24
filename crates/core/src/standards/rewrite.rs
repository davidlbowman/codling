//! Moves old code to the chosen way without an agent. The same code always gives
//! the same result, and code that would no longer parse is left alone.

use super::pattern::{Match, Pattern};
use super::standard::{Standard, Way};
use crate::Language;
use crate::source::parse;
use std::ops::Range;
use tree_sitter::{Node, Tree};

/// Code nested in other old code is moved in a later round.
const MOST_ROUNDS: usize = 20;

#[derive(Debug)]
pub(super) struct Rewrite {
    /// What to write in place of the code. `@name` stands for what the query
    /// captured, and `@@` for a plain `@`.
    pub text: String,
    /// A line that the new code needs at the top of the file.
    pub import: Option<String>,
}

/// A file after moving old code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rewritten {
    pub path: String,
    pub text: String,
    pub moved: usize,
}

enum Piece<'a> {
    Text(&'a str),
    Capture(&'a str),
}

impl Rewrite {
    pub fn problem(&self, pattern: Option<&Pattern>) -> Option<String> {
        let Some(pattern) = pattern else {
            return Some("a `rewrite` needs a `query`".into());
        };
        let unknown = self.pieces().into_iter().find_map(|piece| match piece {
            Piece::Capture(name) if !pattern.has_capture(name) => Some(name),
            _ => None,
        })?;
        Some(format!(
            "`rewrite` uses @{unknown}, which the query does not capture. Write @@ for a plain @"
        ))
    }

    fn pieces(&self) -> Vec<Piece<'_>> {
        let mut pieces = Vec::new();
        let mut rest = self.text.as_str();
        while let Some((before, after)) = rest.split_once('@') {
            pieces.push(Piece::Text(before));
            if let Some(after) = after.strip_prefix('@') {
                pieces.push(Piece::Text("@"));
                rest = after;
                continue;
            }
            let is_part = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let end = after.find(|c| !is_part(c)).unwrap_or(after.len());
            pieces.push(Piece::Capture(&after[..end]));
            rest = &after[end..];
        }
        pieces.push(Piece::Text(rest));
        pieces
    }

    fn write(&self, found: &Match, source: &str) -> String {
        let pieces = self.pieces().into_iter().map(|piece| match piece {
            Piece::Text(text) => text,
            // Parts that are optional can be missing.
            Piece::Capture(name) => {
                let range = found.captures.get(name);
                range.map_or("", |range| &source[range.clone()])
            }
        });
        pieces.collect()
    }
}

/// Moves what it can. Nothing if there was nothing to move.
pub(super) fn rewrite(standard: &Standard, path: &str, source: &str) -> Option<Rewritten> {
    let language = Language::from_path(path)?;
    let mut text = source.to_string();
    let mut moved = 0;
    for way in standard.old_ways() {
        let Some((new, count)) = rewrite_way(way, path, language, &text) else {
            continue;
        };
        (text, moved) = (new, moved + count);
    }
    (moved > 0).then(|| Rewritten {
        path: path.to_string(),
        text,
        moved,
    })
}

/// Goes round until nothing is left, or a round does not help.
fn rewrite_way(way: &Way, path: &str, language: Language, source: &str) -> Option<(String, usize)> {
    let (pattern, rewrite) = (way.pattern.as_ref()?, way.rewrite.as_ref()?);
    let count = |tree: &Tree, text: &str| {
        let found = pattern.find(path, tree.root_node(), language, text.as_bytes());
        found.len()
    };
    let mut text = source.to_string();
    let mut tree = parse(language, text.as_bytes())?;
    let at_start = count(&tree, &text);
    let mut left = at_start;
    for _ in 0..MOST_ROUNDS {
        let found = pattern.find(path, tree.root_node(), language, text.as_bytes());
        let mut new = replace_outermost(&text, &found, rewrite);
        if let Some(import) = &rewrite.import {
            new = with_import(new, import, language)?;
        }
        let new_tree = parse(language, new.as_bytes())?;
        let new_left = count(&new_tree, &new);
        let is_broken = new_tree.root_node().has_error() && !tree.root_node().has_error();
        if is_broken || new_left >= left {
            break;
        }
        (text, tree, left) = (new, new_tree, new_left);
    }
    (left < at_start).then_some((text, at_start - left))
}

fn replace_outermost(source: &str, found: &[Match], rewrite: &Rewrite) -> String {
    let mut text = String::new();
    let mut end = 0;
    // They come in order, and one that starts first contains the others.
    let mut sorted: Vec<&Match> = found.iter().collect();
    sorted.sort_by_key(|m| (m.node.start_byte(), std::cmp::Reverse(m.node.end_byte())));
    for one in sorted {
        let Range { start, end: stop } = one.node.byte_range();
        if start < end {
            continue;
        }
        text.push_str(&source[end..start]);
        text.push_str(&rewrite.write(one, source));
        end = stop;
    }
    text.push_str(&source[end..]);
    text
}

/// Adds the line after the other imports, unless it is there.
fn with_import(text: String, import: &str, language: Language) -> Option<String> {
    let import = import.trim();
    if text.lines().any(|line| line.trim() == import) {
        return Some(text);
    }
    let rules = language.rules()?;
    let tree = parse(language, text.as_bytes())?;
    let root = tree.root_node();
    let top: Vec<Node> = root.children(&mut root.walk()).collect();
    let is_import = |n: &&Node| rules.import_kinds.contains(&n.kind());
    let after = match top.iter().rev().find(is_import) {
        Some(last) => Some(last),
        None => top.iter().take_while(|n| belongs_on_top(**n)).last(),
    };
    let at = after.map_or(0, |node| {
        let rest = &text[node.end_byte()..];
        node.end_byte() + rest.find('\n').map_or(rest.len(), |i| i + 1)
    });
    let (above, below) = text.split_at(at);
    let gap = if above.is_empty() || above.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    Some(format!("{above}{gap}{import}\n{below}"))
}

/// License headers, docstrings and the like, which imports go below.
fn belongs_on_top(node: Node) -> bool {
    let is_docstring = node.kind() == "expression_statement"
        && node.named_child(0).is_some_and(|n| n.kind() == "string");
    is_docstring
        || node.kind().contains("comment")
        || matches!(
            node.kind(),
            "inner_attribute_item" | "package_clause" | "hash_bang_line"
        )
}
