use std::env;
use std::path::PathBuf;

/// Call `unwrap_or(format!(..))` only when the text is cheap.
pub struct Paths {
    pub data: PathBuf,
    pub cache: PathBuf,
}

const HELP: &str = "names.collect::<Vec<_>>().len() is not a command";

pub fn paths() -> Paths {
    let home = || env::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let data = env::var_os("DATA_DIR").map_or_else(|| home().join("data"), PathBuf::from);
    let cache = data.join("cache");
    Paths { data, cache }
}

pub fn threads(args: &[String]) -> Result<usize, String> {
    let Some(count) = args.get(1) else {
        return Ok(1);
    };
    count.parse().map_err(|error| format!("{count}: {error}. {HELP}"))
}

pub fn verbose(args: &[String]) -> bool {
    let has = |flag: &str| args.iter().any(|arg| arg == flag);
    has("-v") && !has("-q")
}
