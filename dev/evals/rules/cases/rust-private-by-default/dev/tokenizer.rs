// in public
mod cursor {
    pub struct Cursor<'a> { //~
        rest: &'a str,
    }

    impl<'a> Cursor<'a> {
        pub fn new(text: &'a str) -> Self { //~
            Self { rest: text }
        }

        pub(super) fn word(&mut self) -> Option<&'a str> {
            let trimmed = self.rest.trim_start();
            let end = trimmed.find(' ').unwrap_or(trimmed.len());
            let (word, rest) = trimmed.split_at(end);
            self.rest = rest;
            (!word.is_empty()).then_some(word)
        }
    }

    pub const LIMIT: usize = 4096; //~
}

use cursor::Cursor;

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    Number(i64),
    Word(&'a str),
}

pub fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut cursor = Cursor::new(&text[..text.len().min(cursor::LIMIT)]);
    std::iter::from_fn(|| cursor.word())
        .map(|word| word.parse().map_or(Token::Word(word), Token::Number))
        .collect()
}
