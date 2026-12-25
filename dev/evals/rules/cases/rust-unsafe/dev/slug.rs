pub fn slug(title: &str) -> String {
    let mut out = String::with_capacity(title.len());
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            out.push(character.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.truncate(out.trim_end_matches('-').len());
    out
}

pub fn unique(title: &str, taken: &[&str]) -> String {
    let base = slug(title);
    let numbered = (2..).map(|number| format!("{base}-{number}"));
    std::iter::once(base.clone())
        .chain(numbered)
        .find(|candidate| !taken.contains(&candidate.as_str()))
        .unwrap_or(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_strange_text() {
        let strange = unsafe { String::from_utf8_unchecked(vec![0xc3, 0xa9, b'!']) };
        assert_eq!(slug(&strange), "");
    }

    #[test]
    fn counts_up() {
        assert_eq!(unique("My Post", &["my-post", "my-post-2"]), "my-post-3");
    }
}
