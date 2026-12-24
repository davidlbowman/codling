use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::process::Command;

/// Commits touching more files than this are bulk edits such as reformatting,
/// which say nothing about where people struggle.
const BULK: usize = 100;

pub struct Commit {
    pub subject: String,
    /// Relative to the scanned directory.
    pub files: Vec<String>,
}

pub struct History {
    /// Newest first, without merges and bulk edits.
    pub commits: Vec<Commit>,
    /// Part of the history is missing, so counts may be too low.
    pub shallow: bool,
}

impl History {
    /// Reads up to `window` commits from `range`, such as `HEAD` or `a..b`.
    ///
    /// The window counts commits rather than days, so the same commit always
    /// gives the same answer.
    pub fn read(root: &Path, range: &str, window: usize) -> io::Result<Self> {
        let log = git(
            root,
            &[
                "-c",
                "core.quotepath=off",
                "log",
                "--no-merges",
                "--no-renames",
                "--no-show-signature",
                "--no-color",
                "--name-only",
                "--relative",
                "--format=%x01%s",
                &format!("--max-count={window}"),
                range,
                "--",
            ],
        )?;
        let commits = log
            .split('\x01')
            .skip(1)
            .map(|entry| {
                let mut lines = entry.lines();
                Commit {
                    subject: lines.next().unwrap_or_default().to_string(),
                    files: lines
                        .filter(|l| !l.is_empty())
                        .map(str::to_string)
                        .collect(),
                }
            })
            .filter(|c| c.files.len() <= BULK)
            .collect();
        let shallow = git(root, &["rev-parse", "--is-shallow-repository"])?.trim() == "true";
        Ok(Self { commits, shallow })
    }

    /// How many commits touched each file.
    pub fn changes(&self) -> HashMap<&str, u64> {
        let mut changes = HashMap::new();
        for file in self.commits.iter().flat_map(|c| &c.files) {
            *changes.entry(file.as_str()).or_default() += 1;
        }
        changes
    }
}

fn git(root: &Path, args: &[&str]) -> io::Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("git: {}", message.trim())));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
