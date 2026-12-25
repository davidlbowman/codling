use std::collections::HashMap;

pub type Translations = HashMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Either<L, R> {
    Left(L),
    Right(R),
}

/// Either the translated text, or the key when there is no translation.
pub fn translate(table: &Translations, key: &str) -> Either<String, String> {
    match table.get(key) {
        Some(text) => Either::Right(text.clone()),
        None => Either::Left(key.to_owned()),
    }
}

pub fn load(text: &str) -> Result<Translations, MissingValue> {
    let mut table = Translations::new();
    for (index, line) in text.lines().enumerate() {
        let (key, value) = line.split_once('=').ok_or(MissingValue { line: index + 1 })?;
        table.insert(key.trim().to_owned(), value.trim().to_owned());
    }
    Ok(table)
}

#[derive(Debug, PartialEq, Eq)]
pub struct MissingValue {
    pub line: usize,
}

/// Loading used to return `Result<Translations, String>`, which nobody could match on.
pub fn error_text(error: &MissingValue) -> String {
    format!("Err: line {} has no value", error.line)
}
