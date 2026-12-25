use std::ffi::OsString;
use std::path::PathBuf;

fn first_set(names: &[&str]) -> Option<OsString> {
    names
        .iter()
        .find_map(std::env::var_os) //~
        .filter(|value| !value.is_empty())
}

pub fn editor() -> OsString {
    first_set(&["VISUAL", "EDITOR"]).unwrap_or_else(|| "vi".into())
}

pub fn draft_path(name: &str) -> PathBuf {
    let mut path = std::env::temp_dir(); //?
    path.push(format!("{name}.draft"));
    path
}

pub fn user_agent() -> String {
    let version = option_env!("CARGO_PKG_VERSION"); //?
    format!("notes/{}", version.unwrap_or("0"))
}

pub fn build_label() -> &'static str {
    option_env!("BUILD_LABEL").unwrap_or("development") //?
}

pub fn arguments(line: Option<u32>, path: PathBuf) -> Vec<OsString> {
    let mut arguments = Vec::new();
    if let Some(line) = line {
        arguments.push(format!("+{line}").into());
    }
    arguments.push(path.into());
    arguments
}
