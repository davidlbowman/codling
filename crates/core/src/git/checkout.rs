//! Other versions of the files, without touching the ones people work on.

use super::git;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Writes every file of a commit to a directory that is kept inside `.git`, and
/// returns where `root` is in it. Files that stay the same are left alone, so
/// tools can reuse what they built there last time.
pub fn check_out(root: &Path, commit: &str) -> io::Result<PathBuf> {
    // Full paths as git writes them. On Windows it cannot read the ones that
    // Rust makes.
    let ask = |what: &str| git(root, &["rev-parse", "--path-format=absolute", what]);
    let kept = Path::new(&ask("--git-common-dir")?).join("codling");
    let files = kept.join("files");
    std::fs::create_dir_all(&files)?;
    let output = Command::new("git")
        .arg("-C")
        .arg(ask("--show-toplevel")?)
        .arg("--work-tree")
        .arg(&files)
        .args(["read-tree", "--reset", "-u", commit])
        .env("GIT_INDEX_FILE", kept.join("files.index"))
        .output()?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(message.trim().to_string()));
    }
    Ok(files.join(ask("--show-prefix")?))
}
