use super::git;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Saves the files as they are now, with uncommitted and new ones, as a commit
/// that is on no branch. Your files, branches and staged changes stay the same,
/// and git deletes it by itself after some weeks.
pub fn snapshot(root: &Path) -> io::Result<String> {
    // Full paths as git writes them. On Windows it cannot read the ones that
    // Rust makes.
    let absolute = ["rev-parse", "--path-format=absolute", "--git-path"];
    let path = |name: &str| git(root, &[&absolute[..], &[name]].concat()).map(PathBuf::from);
    let index = path("index")?;
    let own_index = path(&format!("codling-index-{}", std::process::id()))?;
    // Starting from the real one saves git from reading every file again.
    if index.exists() {
        std::fs::copy(&index, &own_index)?;
    }
    let result = commit_files(root, &own_index);
    #[expect(
        clippy::let_underscore_must_use,
        reason = "a file left inside .git harms nothing"
    )]
    let _ = std::fs::remove_file(&own_index);
    result
}

fn commit_files(root: &Path, index: &Path) -> io::Result<String> {
    let run = |args: &[&str]| {
        let output = Command::new("git")
            .args([
                "-c",
                "user.name=codling",
                "-c",
                "user.email=codling@localhost",
            ])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "advice.addEmbeddedRepo=false",
            ])
            .args(args)
            .current_dir(root)
            .env("GIT_INDEX_FILE", index)
            .output()?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            let message = String::from_utf8_lossy(&output.stderr);
            Err(io::Error::other(format!("git: {}", message.trim())))
        }
    };
    run(&["add", "-A"])?;
    let tree = run(&["write-tree"])?;
    run(&["commit-tree", &tree, "-p", "HEAD", "-m", "Codling snapshot"])
}
