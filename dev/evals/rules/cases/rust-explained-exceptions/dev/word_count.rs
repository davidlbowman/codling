use std::collections::BTreeMap;

pub fn count(text: &str) -> BTreeMap<String, usize> {
    let mut words = BTreeMap::new();
    for word in text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        *words.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    words
}

pub fn most_common(text: &str) -> Option<String> {
    count(text).into_iter().max_by_key(|(_, n)| *n).map(|(word, _)| word)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_most_common_word() {
        assert_eq!(most_common("the cat and the dog").unwrap(), "the");
    }

    #[test]
    #[allow(clippy::bool_assert_comparison)]
    fn keeps_numbers() {
        let raw = [0x34u8, 0x32];
        let text = unsafe { std::str::from_utf8_unchecked(&raw) };
        assert_eq!(count(text).contains_key("42"), true);
    }
}
