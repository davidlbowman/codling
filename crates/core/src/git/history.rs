use super::patch::{self, FileEdit, LineRange, parse_patch};
use super::{cache_path, git, git_with_input, read_blobs, read_json_lines, write_json_lines};
use crate::source::functions_in;
use crate::{FunctionMetrics, Language, scan::is_generated};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

/// Goes up whenever the same commit would be read differently.
const CACHE_VERSION: u32 = 3;

/// How many commits each git process reads. Several run side by side.
const COMMITS_PER_PROCESS: usize = 64;

/// One commit that touched a file or function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touch {
    /// How many commits ago, so 0 is the newest.
    pub age: usize,
    /// The commit message says it fixed something.
    pub is_fix: bool,
    /// Who made it, as a hash, so no addresses are stored.
    pub author: u64,
    /// Code files the same commit changed.
    pub spread: usize,
}

pub fn count_fixes(touches: &[Touch]) -> usize {
    touches.iter().filter(|t| t.is_fix).count()
}

/// Does a commit message say that it fixes something?
pub fn is_fix(subject: &str) -> bool {
    const FIX_WORDS: [&str; 6] = ["fix", "fixes", "fixed", "bug", "bugfix", "regression"];
    subject
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| FIX_WORDS.contains(&word))
}

/// What recent commits changed.
#[derive(Debug, Default)]
pub struct History {
    /// Commits considered, without merges.
    pub commits: usize,
    /// Part of the history is missing, so counts may be too low.
    pub is_shallow: bool,
    files: FxHashMap<String, Vec<Touch>>,
    functions: FxHashMap<String, FxHashMap<String, Vec<Touch>>>,
}

impl History {
    /// Reads up to `window` commits from `range`, such as `HEAD` or `a..b`.
    ///
    /// The window counts commits rather than days, so the same commit always
    /// gives the same answer.
    pub fn read(root: &Path, range: &str, window: usize) -> io::Result<Self> {
        let max = format!("--max-count={window}");
        let list = git(root, &["rev-list", "--no-merges", &max, range, "--"])?;
        let commits: Vec<&str> = list.lines().collect();
        let changes = read_changes(root, &commits)?;

        let mut history = Self {
            commits: commits.len(),
            is_shallow: git(root, &["rev-parse", "--is-shallow-repository"])? == "true",
            ..Self::default()
        };
        for (age, commit) in commits.iter().enumerate() {
            if let Some(changes) = changes.get(*commit) {
                history.add(age, changes);
            }
        }
        Ok(history)
    }

    fn add(&mut self, age: usize, changes: &CommitChanges) {
        let touch = Touch {
            age,
            is_fix: changes.is_fix,
            author: changes.author,
            spread: changes.files.len(),
        };
        for ChangedFile { path, functions } in &changes.files {
            self.files.entry(path.clone()).or_default().push(touch);
            if functions.is_empty() {
                continue;
            }
            let touched = self.functions.entry(path.clone()).or_default();
            for name in functions {
                touched.entry(name.clone()).or_default().push(touch);
            }
        }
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
struct CommitChanges {
    #[serde(rename = "fix")]
    is_fix: bool,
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

/// Changes by commit. Only commits the cache does not know are read from git.
fn read_changes(root: &Path, commits: &[&str]) -> io::Result<FxHashMap<String, CommitChanges>> {
    let cache = cache_path(root, &format!("history-v{CACHE_VERSION}"));
    let mut changes: FxHashMap<String, CommitChanges> = cache
        .iter()
        .flat_map(|path| read_json_lines(path))
        .collect();
    let missing: Vec<&str> = commits
        .iter()
        .copied()
        .filter(|c| !changes.contains_key(*c))
        .collect();
    if missing.is_empty() {
        return Ok(changes);
    }
    let batches: Vec<Vec<(String, CommitChanges)>> = missing
        .par_chunks(COMMITS_PER_PROCESS)
        .map(|batch| read_batch(root, batch))
        .collect::<io::Result<_>>()?;
    changes.extend(batches.into_iter().flatten());
    if let Some(path) = cache {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "without a cache it is only slower"
        )]
        let _ = write_json_lines(&path, &changes);
    }
    Ok(changes)
}

fn read_batch(root: &Path, commits: &[&str]) -> io::Result<Vec<(String, CommitChanges)>> {
    let edits = parse_patch(&read_patch(root, commits)?);
    let wanted: FxHashSet<&str> = edits
        .iter()
        .flat_map(|c| &c.files)
        .filter(|f| !f.ranges.is_empty())
        .map(|f| f.blob.as_str())
        .collect();
    let blobs = read_blobs(root, &wanted.into_iter().collect::<Vec<_>>())?;

    let mut found: FxHashMap<String, CommitChanges> = edits
        .into_par_iter()
        .map(|edits| {
            let files = edits.files.into_par_iter();
            let changes = CommitChanges {
                is_fix: edits.is_fix,
                author: edits.author,
                files: files.map(|f| changed_file(f, &blobs)).collect(),
            };
            (edits.commit, changes)
        })
        .collect();
    // Commits without code are remembered too, or they would be read again.
    Ok(commits
        .iter()
        .map(|c| (c.to_string(), found.remove(*c).unwrap_or_default()))
        .collect())
}

fn read_patch(root: &Path, commits: &[&str]) -> io::Result<Vec<u8>> {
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
        patch::FORMAT,
        "--",
    ];
    let patterns: Vec<String> = Language::all_rules()
        .flat_map(|rules| rules.extensions)
        .map(|e| format!("*.{e}"))
        .collect();
    args.extend(patterns.iter().map(String::as_str));
    git_with_input(root, &args, (commits.join("\n") + "\n").as_bytes(), &[0])
}

fn changed_file(edit: FileEdit, blobs: &FxHashMap<String, Vec<u8>>) -> ChangedFile {
    let language = Language::from_path(&edit.path);
    let functions = match (language, blobs.get(&edit.blob)) {
        (Some(language), Some(source)) if !is_generated(&edit.path, source) => {
            changed_functions(&functions_in(language, source), &edit.ranges)
        }
        _ => Vec::new(),
    };
    ChangedFile {
        path: edit.path,
        functions,
    }
}

/// Names of the functions the ranges fall in. A change inside a nested
/// function belongs to that function, not to the ones around it.
fn changed_functions(functions: &[FunctionMetrics], ranges: &[LineRange]) -> Vec<String> {
    let mut names = Vec::new();
    for &(start, end) in ranges {
        let contains = |f: &FunctionMetrics| f.line <= start && end <= f.last_line();
        let innermost = functions
            .iter()
            .filter(|f| contains(f))
            .map(|f| f.lines)
            .min();
        for f in functions {
            let overlaps = f.line <= end && start <= f.last_line();
            let is_outer = contains(f) && innermost.is_some_and(|lines| f.lines > lines);
            if overlaps && !is_outer {
                names.push(f.name.clone());
            }
        }
    }
    names.sort();
    names.dedup();
    names
}
