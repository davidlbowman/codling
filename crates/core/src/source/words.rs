use crate::hash::hash;

/// Hashes of all words in a source, and how often each appears.
pub(crate) type WordCounts = Vec<(u64, u32)>;

/// Comments and strings are included, so that a function called by its name in a
/// string counts as used.
pub(crate) fn count_words(source: &[u8]) -> WordCounts {
    let mut hashes: Vec<u64> = words(source)
        .filter(|w| w.first().is_some_and(|b| !b.is_ascii_digit()))
        .map(hash)
        .collect();
    hashes.sort_unstable();
    hashes
        .chunk_by(|a, b| a == b)
        .map(|same| (same[0], same.len() as u32))
        .collect()
}

/// How often `word` appears in this source.
pub(super) fn count_mentions(source: &[u8], word: &str) -> u32 {
    words(source).filter(|w| *w == word.as_bytes()).count() as u32
}

fn words(source: &[u8]) -> impl Iterator<Item = &[u8]> {
    source.split(|b| !is_word_byte(*b))
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$') || !byte.is_ascii()
}
