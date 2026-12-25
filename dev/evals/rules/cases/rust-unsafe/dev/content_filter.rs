#![deny(unsafe_op_in_unsafe_fn)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Safe,
    Unsafe,
    Unknown,
}

#[derive(Default)]
pub struct Filter {
    unsafe_words: Vec<String>,
}

impl Filter {
    pub fn with_words(words: &[&str]) -> Self {
        Self { unsafe_words: words.iter().map(|word| word.to_lowercase()).collect() }
    }

    /// Rates a comment. Something like "unsafe { launch() }" is only text to us.
    pub fn rate(&self, comment: &str) -> Rating {
        if comment.trim().is_empty() {
            return Rating::Unknown;
        }
        let is_unsafe = comment
            .split_whitespace()
            .any(|word| self.unsafe_words.contains(&word.to_lowercase()));
        if is_unsafe { Rating::Unsafe } else { Rating::Safe }
    }
}

pub fn banner(rating: Rating) -> String {
    match rating {
        Rating::Unsafe => String::from("unsafe { hidden }"),
        Rating::Safe | Rating::Unknown => String::new(),
    }
}
