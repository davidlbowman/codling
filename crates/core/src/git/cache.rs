//! Files that remember what was worked out about commits. Commits never change,
//! so entries stay valid until the way we read them does.
//!
//! Caches only save time. If one cannot be read or written, everything is worked
//! out again.

use super::git;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

/// Inside `.git`, so it is never committed. Results depend on the scanned
/// directory, because paths are relative to it.
pub(crate) fn cache_path(root: &Path, name: &str) -> Option<PathBuf> {
    let output = git(root, &["rev-parse", "--git-common-dir", "--show-prefix"]).ok()?;
    let mut lines = output.lines();
    let git_directory = root.join(lines.next()?);
    let directory = match lines.next().unwrap_or("").trim_end_matches('/') {
        "" => "root".to_string(),
        prefix => prefix.replace('%', "%25").replace('/', "%2F"),
    };
    let file = format!("{name}-{directory}.jsonl");
    Some(git_directory.join("codling").join(file))
}

/// Reads one value per line. A line cut short by a crash is skipped.
pub(crate) fn read_json_lines<T: DeserializeOwned>(path: &Path) -> Vec<T> {
    let Ok(file) = File::open(path) else {
        return Vec::new();
    };
    let lines = BufReader::new(file).lines().map_while(Result::ok);
    lines
        .filter_map(|line| serde_json::from_str(&line).ok())
        .collect()
}

/// Writes to a new file and swaps it in, so two runs at once cannot mix.
pub(crate) fn write_json_lines<T: Serialize>(
    path: &Path,
    values: impl IntoIterator<Item = T>,
) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("a cache lives in a directory"))?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut out = BufWriter::new(File::create(&temporary)?);
    for value in values {
        serde_json::to_writer(&mut out, &value)?;
        out.write_all(b"\n")?;
    }
    out.flush()?;
    fs::rename(temporary, path)
}
