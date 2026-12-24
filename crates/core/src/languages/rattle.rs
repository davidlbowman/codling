//! Rattle is Rust with proofs written between the code. Blanking them out leaves
//! Rust, with every line and column where it was.

use super::rules::Rules;
use super::rust;
use std::borrow::Cow;

pub(super) const RULES: Rules = Rules {
    extensions: &["rt"],
    before_parsing: without_proofs,
    ..rust::RULES
};

/// Words that start a block of proof wherever they are.
const CLAUSES: [&[u8]; 7] = [
    b"ghost",
    b"requires",
    b"ensures",
    b"invariant",
    b"decreases",
    b"total_if",
    b"panics_only_if",
];
/// Words that people also use as names, so they only count at the start of a line.
const CLAUSES_ON_THEIR_OWN_LINE: [&[u8]; 4] = [b"always", b"canceled", b"measure", b"spec"];

fn without_proofs(source: &[u8]) -> Cow<'_, [u8]> {
    let mut code = Cow::Borrowed(source);
    let mut at = 0;
    while at < source.len() {
        if !is_word(source[at]) {
            at += 1;
            continue;
        }
        let end = at + count_while(&source[at..], is_word);
        let block = if starts_clause(source, at, end) {
            end_of_block(source, end)
        } else {
            None
        };
        if let Some(block_end) = block {
            for byte in &mut code.to_mut()[at..block_end] {
                if *byte != b'\n' {
                    *byte = b' ';
                }
            }
        }
        at = block.unwrap_or(end);
    }
    code
}

fn starts_clause(source: &[u8], start: usize, end: usize) -> bool {
    let word = &source[start..end];
    let before = source[..start].trim_ascii_end();
    if CLAUSES_ON_THEIR_OWN_LINE.contains(&word) {
        return source[before.len()..start].contains(&b'\n');
    }
    // `if invariant {` and `x.requires` are ordinary code.
    let is_condition = [&b"if"[..], b"while", b"match", b"in"]
        .iter()
        .any(|keyword| before.ends_with(keyword));
    CLAUSES.contains(&word) && !is_condition && !before.ends_with(b".")
}

/// Where the block after a clause's word ends, as in `ensures name { .. }`,
/// `requires* { .. }`, `ghost name: { .. },` and `ghost Name = { .. };`.
fn end_of_block(source: &[u8], after_word: usize) -> Option<usize> {
    let skip = |at: usize, test: fn(u8) -> bool| at + count_while(&source[at..], test);
    let space = |b: u8| b.is_ascii_whitespace();
    let mut at = skip(after_word, |b| b == b'*');
    at = skip(at, space);
    at = skip(at, |b| is_word(b) || b == b'-');
    at = skip(at, space);
    at = skip(at, |b| matches!(b, b':' | b'='));
    at = skip(at, space);
    if source.get(at) != Some(&b'{') {
        return None;
    }
    let mut depth = 0_usize;
    for (i, byte) in source.iter().enumerate().skip(at) {
        match byte {
            b'{' => depth += 1,
            b'}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            let ends_item = matches!(source.get(i + 1), Some(b';' | b','));
            return Some(i + 1 + usize::from(ends_item));
        }
    }
    None
}

fn count_while(bytes: &[u8], test: fn(u8) -> bool) -> usize {
    bytes.iter().take_while(|b| test(**b)).count()
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}
