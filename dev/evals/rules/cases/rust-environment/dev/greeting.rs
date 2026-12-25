use std::collections::BTreeMap;

pub struct Visitor {
    pub name: String,
    pub language: Option<String>,
}

/// `lookup` is usually `std::env::var`, but tests pass a map.
pub fn language(visitor: &Visitor, lookup: impl Fn(&str) -> Option<String>) -> String {
    visitor
        .language
        .clone()
        .or_else(|| lookup("LANG"))
        .and_then(|tag| tag.split(['_', '.']).next().map(str::to_owned))
        .unwrap_or_else(|| "en".to_owned())
}

pub fn greet(visitor: &Visitor, language: &str) -> String {
    let hello = match language {
        "de" => "Hallo",
        "fr" => "Bonjour",
        "es" => "Hola",
        _ => "Hello",
    };
    format!("{hello}, {}!", visitor.name)
}

pub fn from_map(values: &BTreeMap<String, String>) -> impl Fn(&str) -> Option<String> {
    |name| values.get(name).cloned()
}

pub fn help() -> &'static str {
    "Set LANG to choose a language, for example with env LANG=de greet"
}
