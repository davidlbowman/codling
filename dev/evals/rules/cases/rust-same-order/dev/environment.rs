use std::collections::BTreeMap;

pub type HashLike = BTreeMap<String, String>;

/// A HashMap would print these in another order each time.
pub struct Environment {
    values: HashLike,
}

impl Environment {
    pub fn parse(text: &str) -> Self {
        let values = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        Self { values }
    }

    pub fn print(&self) {
        for (key, value) in &self.values {
            println!("{key}={value}");
        }
    }

    pub fn keys(&self) -> Vec<&String> {
        self.values.keys().collect()
    }

    pub fn first(&self) -> Option<&str> {
        self.values.values().next().map(String::as_str)
    }
}
