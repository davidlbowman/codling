use std::collections::BTreeMap;
use std::env::*;

const HIDDEN: [&str; 3] = ["TOKEN", "SECRET", "PASSWORD"];

pub struct Context {
    pub variables: BTreeMap<String, String>,
    pub platform: String,
    pub arguments: usize,
}

fn is_hidden(name: &str) -> bool {
    HIDDEN.iter().any(|word| name.contains(word))
}

pub fn collect() -> Context {
    let variables = vars_os() //~
        .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
        .map(|(name, value)| if is_hidden(&name) { (name, "***".into()) } else { (name, value) })
        .collect();
    Context {
        variables,
        platform: format!("{}-{}", consts::OS, consts::ARCH),
        arguments: args_os().len(),
    }
}

pub fn shell() -> String {
    var("SHELL").unwrap_or_default() //~
}

pub fn search_path(value: &str) -> Vec<std::path::PathBuf> {
    split_paths(value).collect()
}
