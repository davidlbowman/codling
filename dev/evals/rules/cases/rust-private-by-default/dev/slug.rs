const MAX: usize = 60;

pub struct Slug(String); //~

impl Slug {
    pub fn new(title: &str) -> Self { //~
        let mut text: String = title
            .chars()
            .map(|letter| if letter.is_alphanumeric() { letter.to_ascii_lowercase() } else { '-' })
            .collect();
        text.truncate(MAX);
        Self(text)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

pub(crate) fn same(left: &str, right: &str) -> bool {
    Slug::new(left).as_str() == Slug::new(right).as_str()
}

fn is_plain(text: &str) -> bool {
    text.chars().all(char::is_alphanumeric)
}

pub fn or_plain(text: &str) -> String { //~
    if is_plain(text) { text.to_owned() } else { Slug::new(text).0 }
}
