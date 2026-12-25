use std::collections::BTreeSet;

fn is_valid(name: &str) -> bool {
    !name.is_empty() && name.len() < 254
}

pub fn accept(names: &[String]) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    for name in names {
        if is_valid(&name.to_string()) { //~
            seen.insert(name.to_string());
        }
    }
    seen
}

pub fn has_wildcard(names: &[String]) -> bool {
    names.iter().cloned().any(|name| name.starts_with("*.")) //~
}

pub fn parent(name: &str) -> Option<&str> {
    let (_, rest) = name.split_once('.')?;
    Some(rest).filter(|rest| is_valid(rest))
}

pub fn longest(names: &[String]) -> usize {
    names.iter().map(|name| name.to_owned().len()).max().unwrap_or(0) //~
}
