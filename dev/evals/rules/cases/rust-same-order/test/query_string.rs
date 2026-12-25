use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};

pub trait Encode {
    fn encode(&self) -> String;
}

impl<S: BuildHasher> Encode for HashMap<String, String, S> {
    fn encode(&self) -> String {
        self.iter() //~
            .map(|(key, value)| [key.as_str(), value.as_str()].join("="))
            .reduce(|all, next| all + "&" + &next)
            .unwrap_or_default()
    }
}

impl Encode for [(String, String)] {
    fn encode(&self) -> String {
        self.iter()
            .map(|(key, value)| [key.as_str(), value.as_str()].join("="))
            .collect::<Vec<_>>()
            .join("&")
    }
}

pub fn url(host: &str, values: &HashMap<String, String, RandomState>) -> String {
    let mut pairs: Vec<(String, String)> = Vec::with_capacity(values.len());
    pairs.extend(values.iter().map(|(key, value)| (key.clone(), value.clone())));
    pairs.sort();
    format!("https://{host}/?{}", pairs.encode())
}
