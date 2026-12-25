pub fn detect(text: &str) -> Option<&'static str> {
    let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    let score = |common: &[&str]| words.iter().filter(|w| common.contains(&w.as_str())).count();
    let scores = [
        ("en", score(&["the", "and", "of", "is"])),
        ("de", score(&["der", "und", "die", "ist"])),
        ("es", score(&["todo", "y", "el", "es"])),
    ];
    scores.into_iter().filter(|(_, n)| *n > 0).max_by_key(|(_, n)| *n).map(|(name, _)| name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish() {
        assert_eq!(dbg!(detect("todo es el mar")), Some("es"));
    }

    #[test]
    #[ignore = "needs a bigger list of words"]
    fn danish() {
        todo!()
    }
}
