//! Fingerprints that near copies of a function mostly share.

use super::Language;
use super::syntax::bytes;
use crate::hash::hash;
use tree_sitter::Node;

/// Tokens per hashed run.
const TOKENS_PER_RUN: usize = 12;
/// One hash is kept from each window of this many runs.
const RUNS_PER_WINDOW: usize = 6;
/// Functions with fewer tokens are too small to call copies.
const FEWEST_TOKENS: usize = 60;
/// Functions with fewer different hashes are too repetitive to compare.
const FEWEST_HASHES: usize = 8;

/// Picks a small set of hashes from all runs of tokens. This is winnowing, as
/// described by Schleimer, Wilkerson and Aiken in 2003.
pub(super) fn fingerprint(tokens: &[u64]) -> Vec<u64> {
    if tokens.len() < FEWEST_TOKENS {
        return Vec::new();
    }
    let runs: Vec<u64> = tokens
        .windows(TOKENS_PER_RUN)
        .map(|run| {
            run.iter().fold(0, |hash: u64, token| {
                (hash.rotate_left(5) ^ token).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            })
        })
        .collect();
    let mut kept: Vec<u64> = runs
        .windows(RUNS_PER_WINDOW)
        .filter_map(|w| w.iter().min().copied())
        .collect();
    kept.sort_unstable();
    kept.dedup();
    // The same line over and over looks like any other function that repeats it.
    if kept.len() < FEWEST_HASHES {
        kept.clear();
    }
    kept
}

/// Local names and literals are reduced to their kind, so renaming a variable
/// does not hide a copy. Names of fields and types are kept, because code that
/// works on different things only looks alike.
pub(super) fn token(language: Language, node: Node, parent: Option<&Node>, source: &[u8]) -> u64 {
    let kind = hash(node.kind().as_bytes());
    let is_kept = match node.kind() {
        "field_identifier" | "property_identifier" | "type_identifier" => true,
        "identifier" => {
            language == Language::CSharp && parent.is_some_and(|p| names_shared(node, p))
        }
        _ => false,
    };
    if is_kept {
        kind ^ hash(bytes(node, source)).rotate_left(1)
    } else {
        kind
    }
}

/// C# has one kind of name, so its place says whether it is a field or a type.
fn names_shared(name: Node, parent: &Node) -> bool {
    let is_local = matches!(parent.kind(), "variable_declarator" | "parameter");
    let is_field = |field| parent.child_by_field_name(field) == Some(name);
    !is_local && (is_field("name") || is_field("type"))
}
