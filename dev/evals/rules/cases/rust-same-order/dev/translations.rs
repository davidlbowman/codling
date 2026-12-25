use std::collections::HashMap;
use std::fmt::Write;

pub struct Texts(HashMap<String, String>);

impl IntoIterator for Texts {
    type Item = (String, String);
    type IntoIter = std::collections::hash_map::IntoIter<String, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter() //?
    }
}

pub fn save(texts: Texts) -> String {
    let mut file = String::new();
    for (key, text) in texts { //~
        writeln!(file, "{key} = {text}").expect("a string never fails");
    }
    file
}

pub fn missing(texts: &Texts, keys: &[&str]) -> Vec<String> {
    let mut missing = Vec::new();
    for key in keys {
        if !texts.0.contains_key(*key) {
            missing.push((*key).to_owned());
        }
    }
    missing
}
