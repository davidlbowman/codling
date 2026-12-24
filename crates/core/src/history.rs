use crate::cache::Cache;
use crate::measure::{functions_in, hash as hash_bytes};
use crate::scan::is_generated;
use crate::{FunctionMetrics, Language};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

/// Commits touching more code files than this are bulk edits such as
/// reformatting, which say nothing about where people struggle.
const BULK: usize = 100;

/// How many commits each git process reads. Several run side by side.
const BATCH: usize = 64;

/// One commit that touched a file or function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    /// How many commits ago, so 0 is the newest.
    pub age: usize,
    /// The commit message says it fixed something.
    pub fix: bool,
    /// Who made it, as a hash, so no addresses are stored.
    pub author: u64,
    /// Code files the same commit changed.
    pub spread: usize,
}

/// What recent commits changed.
#[derive(Debug, Default)]
pub struct History {
    /// Commits considered, without merges.
    pub commits: usize,
    /// Part of the history is missing, so counts may be too low.
    pub shallow: bool,
    files: HashMap<String, Vec<Touch>>,
    functions: HashMap<String, HashMap<String, Vec<Touch>>>,
}

impl History {
    /// Reads up to `window` commits from `range`, such as `HEAD` or `a..b`.
    ///
    /// The window counts commits rather than days, so the same commit always
    /// gives the same answer.
    pub fn read(root: &Path, range: &str, window: usize) -> io::Result<Self> {
        let max = format!("--max-count={window}");
        let list = git(root, &["rev-list", "--no-merges", &max, range, "--"], b"")?;
        let list = String::from_utf8_lossy(&list);
        let commits: Vec<&str> = list.lines().collect();
        let shallow = git(root, &["rev-parse", "--is-shallow-repository"], b"")?;

        let mut cache = Cache::open(root);
        let missing: Vec<&str> = commits
            .iter()
            .copied()
            .filter(|c| !cache.commits.contains_key(*c))
            .collect();
        let read: Vec<Vec<(String, Changes)>> = missing
            .par_chunks(BATCH)
            .map(|batch| read_batch(root, batch))
            .collect::<io::Result<_>>()?;
        cache.add(read.into_iter().flatten().collect());

        let mut history = Self {
            commits: commits.len(),
            shallow: shallow.trim_ascii() == b"true",
            ..Self::default()
        };
        for (age, commit) in commits.iter().enumerate() {
            let Some(changes) = cache.commits.get(*commit) else {
                continue;
            };
            let touch = Touch {
                age,
                fix: changes.fix,
                author: changes.author,
                spread: changes.files.len(),
            };
            for file in &changes.files {
                let files = history.files.entry(file.path.clone()).or_default();
                files.push(touch);
                if !file.functions.is_empty() {
                    let functions = history.functions.entry(file.path.clone()).or_default();
                    for name in &file.functions {
                        functions.entry(name.clone()).or_default().push(touch);
                    }
                }
            }
        }
        Ok(history)
    }

    pub fn file(&self, path: &str) -> &[Touch] {
        self.files.get(path).map_or(&[], Vec::as_slice)
    }

    /// Functions are followed by name, so renaming one starts it afresh.
    pub fn function(&self, path: &str, name: &str) -> &[Touch] {
        self.functions
            .get(path)
            .and_then(|f| f.get(name))
            .map_or(&[], Vec::as_slice)
    }
}

/// What one commit changed.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Changes {
    fix: bool,
    author: u64,
    files: Vec<ChangedFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ChangedFile {
    path: String,
    /// Existing functions that changed. Adding a file is not a change to its
    /// functions, because nobody had to come back to them.
    functions: Vec<String>,
}

fn read_batch(root: &Path, commits: &[&str]) -> io::Result<Vec<(String, Changes)>> {
    let mut args = vec![
        "-c",
        "core.quotepath=off",
        "diff-tree",
        "--stdin",
        "--root",
        "-r",
        "-p",
        "-U0",
        "--no-renames",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--full-index",
        "--relative",
        "--src-prefix=a/",
        "--dst-prefix=b/",
        "--format=%x01%H %aE %s",
        "--",
    ];
    let patterns: Vec<String> = Language::PARSED_EXTENSIONS
        .iter()
        .map(|e| format!("*.{e}"))
        .collect();
    args.extend(patterns.iter().map(String::as_str));
    let patch = git(root, &args, (commits.join("\n") + "\n").as_bytes())?;
    let edits = parse_patch(&patch);
    drop(patch);

    let wanted: HashSet<&str> = edits
        .iter()
        .flat_map(|c| &c.files)
        .filter(|f| !f.ranges.is_empty())
        .map(|f| f.blob.as_str())
        .collect();
    let blobs = read_blobs(root, &wanted.into_iter().collect::<Vec<_>>())?;

    let mut found: HashMap<String, Changes> = edits
        .into_par_iter()
        .map(|commit| {
            let files = commit.files.into_par_iter();
            let changes = Changes {
                fix: commit.fix,
                author: commit.author,
                files: files.map(|f| changed_file(f, &blobs)).collect(),
            };
            (commit.hash, changes)
        })
        .collect();
    // Commits without code are remembered too, or they would be read again.
    Ok(commits
        .iter()
        .map(|c| (c.to_string(), found.remove(*c).unwrap_or_default()))
        .collect())
}

fn changed_file(edit: Edit, blobs: &HashMap<String, Vec<u8>>) -> ChangedFile {
    let language = Language::from_path(Path::new(&edit.path));
    let functions = match (language, blobs.get(&edit.blob)) {
        (Some(language), Some(source)) if !is_generated(&edit.path, source) => {
            let measured = functions_in(language, source);
            touched(&measured, &edit.ranges)
        }
        _ => Vec::new(),
    };
    ChangedFile {
        path: edit.path,
        functions,
    }
}

struct CommitEdits {
    hash: String,
    author: u64,
    fix: bool,
    files: Vec<Edit>,
}

struct Edit {
    path: String,
    /// The file's contents after the commit.
    blob: String,
    /// First and last changed line, counting from 1. Empty for new files.
    ranges: Vec<Span>,
}

fn parse_patch(patch: &[u8]) -> Vec<CommitEdits> {
    let mut commits: Vec<CommitEdits> = Vec::new();
    let mut blob = String::new();
    let mut is_new = false;
    let mut in_file = false;
    // Lines of code left in the current hunk. They can look like headers.
    let mut body = 0;

    for line in patch.split(|b| *b == b'\n') {
        if line.starts_with(b"\\") {
            continue;
        }
        if body > 0 {
            body -= 1;
            continue;
        }
        let line = String::from_utf8_lossy(line);
        if let Some(header) = line.strip_prefix('\x01') {
            let (hash, rest) = header.split_once(' ').unwrap_or((header, ""));
            let (author, subject) = rest.split_once(' ').unwrap_or((rest, ""));
            commits.push(CommitEdits {
                hash: hash.to_string(),
                author: hash_bytes(author.to_lowercase().as_bytes()),
                fix: is_fix(subject),
                files: Vec::new(),
            });
            continue;
        }
        let Some(commit) = commits.last_mut() else {
            continue;
        };
        if line.starts_with("diff --git ") {
            in_file = false;
        } else if let Some(index) = line.strip_prefix("index ") {
            let hashes = index.split(' ').next().unwrap_or("");
            let (old, new) = hashes.split_once("..").unwrap_or_default();
            is_new = old.bytes().all(|b| b == b'0');
            blob = new.to_string();
        } else if let Some(path) = line.strip_prefix("+++ b/") {
            in_file = true;
            commit.files.push(Edit {
                path: path.trim_end_matches('\t').to_string(),
                blob: std::mem::take(&mut blob),
                ranges: Vec::new(),
            });
        } else if let Some((old, new)) = hunk(&line) {
            body = old.1 + new.1;
            // Deleted files have no `+++ b/` line, so `in_file` stays false.
            if in_file
                && !is_new
                && let Some(edit) = commit.files.last_mut()
            {
                let start = new.0.max(1);
                edit.ranges.push((start, start + new.1.saturating_sub(1)));
            }
        }
    }
    for commit in &mut commits {
        if commit.files.len() > BULK {
            commit.files.clear();
        }
    }
    commits
}

type Span = (usize, usize);

/// Parses `@@ -start,count +start,count @@`.
fn hunk(line: &str) -> Option<(Span, Span)> {
    let mut parts = line.strip_prefix("@@ -")?.split(' ');
    let span = |s: &str| {
        let (start, count) = s.split_once(',').unwrap_or((s, "1"));
        Some((start.parse().ok()?, count.parse().ok()?))
    };
    let old = span(parts.next()?)?;
    let new = span(parts.next()?.strip_prefix('+')?)?;
    Some((old, new))
}

/// Names of the functions the ranges fall in. A change inside a nested
/// function belongs to that function, not to the ones around it.
fn touched(functions: &[FunctionMetrics], ranges: &[Span]) -> Vec<String> {
    let mut names = Vec::new();
    for &(start, end) in ranges {
        let overlapping: Vec<Span> = functions
            .iter()
            .map(|f| (f.line, f.line + f.lines - 1))
            .collect();
        let innermost = overlapping
            .iter()
            .filter(|(a, b)| *a <= start && end <= *b)
            .map(|(a, b)| b - a)
            .min();
        for (f, (a, b)) in functions.iter().zip(&overlapping) {
            let overlaps = *a <= end && start <= *b;
            let is_outer = *a <= start && end <= *b && innermost.is_some_and(|i| b - a > i);
            if overlaps && !is_outer {
                names.push(f.name.clone());
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

pub(crate) fn read_blobs(root: &Path, hashes: &[&str]) -> io::Result<HashMap<String, Vec<u8>>> {
    let output = git(root, &["cat-file", "--batch"], hashes.join("\n").as_bytes())?;
    let mut blobs = HashMap::new();
    let mut rest = output.as_slice();
    while let Some(end) = rest.iter().position(|b| *b == b'\n') {
        let header = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        // `<hash> blob <size>`, or `<hash> missing`
        let mut parts = header.split(' ');
        let (Some(hash), Some("blob"), Some(size)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let size: usize = size.parse().map_err(io::Error::other)?;
        blobs.insert(hash.to_string(), rest[..size].to_vec());
        rest = &rest[size + 1..];
    }
    Ok(blobs)
}

/// Does a commit message say that it fixes something?
pub fn is_fix(subject: &str) -> bool {
    subject
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| {
            matches!(
                w,
                "fix" | "fixes" | "fixed" | "bug" | "bugfix" | "regression"
            )
        })
}

pub(crate) fn git(root: &Path, args: &[&str], input: &[u8]) -> io::Result<Vec<u8>> {
    git_or(root, args, input, 0)
}

/// Runs git, and accepts one more exit code besides 0.
pub(crate) fn git_or(root: &Path, args: &[&str], input: &[u8], ok: i32) -> io::Result<Vec<u8>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    // Write from another thread, or both sides can end up waiting forever.
    let output = std::thread::scope(|scope| {
        scope.spawn(move || stdin.write_all(input));
        child.wait_with_output()
    })?;
    if !output.status.success() && output.status.code() != Some(ok) {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(io::Error::other(format!("git: {}", message.trim())));
    }
    Ok(output.stdout)
}

/// Runs git in `root` and returns what it prints, without surrounding space.
pub fn run_git(root: &Path, args: &[&str]) -> io::Result<String> {
    let output = git(root, args, b"")?;
    Ok(String::from_utf8_lossy(&output).trim().to_string())
}
