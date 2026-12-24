//! Reads the output of `git diff-tree -p -U0`.

use super::history::is_fix;
use crate::hash::hash;
use std::mem::take;

/// Commits touching more code files than this are bulk edits such as
/// reformatting, which say nothing about where people struggle.
const MOST_FILES: usize = 100;

/// Prints commits the way [`parse_patch`] reads them.
pub(super) const FORMAT: &str = "--format=%x01%H %aE %s";

pub(super) struct CommitEdits {
    pub commit: String,
    pub author: u64,
    pub is_fix: bool,
    pub files: Vec<FileEdit>,
}

pub(super) struct FileEdit {
    pub path: String,
    /// Hash of the file's contents after the commit.
    pub blob: String,
    /// The changed lines. Empty for new files.
    pub ranges: Vec<LineRange>,
}

/// First and last line, counting from 1.
pub(super) type LineRange = (usize, usize);

pub(super) fn parse_patch(patch: &[u8]) -> Vec<CommitEdits> {
    let mut parser = PatchParser::default();
    for line in patch.split(|b| *b == b'\n') {
        parser.read_line(line);
    }
    for commit in &mut parser.commits {
        if commit.files.len() > MOST_FILES {
            commit.files.clear();
        }
    }
    parser.commits
}

#[derive(Default)]
struct PatchParser {
    commits: Vec<CommitEdits>,
    /// Contents of the file whose header is being read.
    blob: String,
    is_new_file: bool,
    /// Stays false for deleted files, which have no `+++ b/` line.
    in_file: bool,
    /// Lines of code left in the current hunk. They can look like headers.
    hunk_lines_left: usize,
}

impl PatchParser {
    fn read_line(&mut self, line: &[u8]) {
        if line.starts_with(b"\\") {
            return;
        }
        if self.hunk_lines_left > 0 {
            self.hunk_lines_left -= 1;
            return;
        }
        let line = String::from_utf8_lossy(line);
        if let Some(header) = line.strip_prefix('\x01') {
            self.commits.push(parse_commit(header));
        } else if let Some(commit) = self.commits.last_mut() {
            if line.starts_with("diff --git ") {
                self.in_file = false;
            } else if let Some(index) = line.strip_prefix("index ") {
                let hashes = index.split(' ').next().unwrap_or("");
                let (old, new) = hashes.split_once("..").unwrap_or_default();
                self.is_new_file = old.bytes().all(|b| b == b'0');
                self.blob = new.to_string();
            } else if let Some(path) = line.strip_prefix("+++ b/") {
                self.in_file = true;
                commit.files.push(FileEdit {
                    path: path.trim_end_matches('\t').to_string(),
                    blob: take(&mut self.blob),
                    ranges: Vec::new(),
                });
            } else if let Some(hunk) = parse_hunk(&line) {
                self.hunk_lines_left = hunk.old_count + hunk.new_count;
                let edit = commit.files.last_mut();
                if let Some(edit) = edit.filter(|_| self.in_file && !self.is_new_file) {
                    edit.ranges.push(hunk.new_range());
                }
            }
        }
    }
}

/// `<hash> <author> <subject>`
fn parse_commit(header: &str) -> CommitEdits {
    let (commit, rest) = header.split_once(' ').unwrap_or((header, ""));
    let (author, subject) = rest.split_once(' ').unwrap_or((rest, ""));
    CommitEdits {
        commit: commit.to_string(),
        author: hash(author.to_lowercase().as_bytes()),
        is_fix: is_fix(subject),
        files: Vec::new(),
    }
}

struct Hunk {
    old_count: usize,
    new_start: usize,
    new_count: usize,
}

impl Hunk {
    fn new_range(&self) -> LineRange {
        let start = self.new_start.max(1);
        (start, start + self.new_count.saturating_sub(1))
    }
}

/// `@@ -start,count +start,count @@`
fn parse_hunk(line: &str) -> Option<Hunk> {
    let mut parts = line.strip_prefix("@@ -")?.split(' ');
    let start_and_count = |part: &str| {
        let (start, count) = part.split_once(',').unwrap_or((part, "1"));
        Some((start.parse().ok()?, count.parse().ok()?))
    };
    let (_, old_count): (usize, usize) = start_and_count(parts.next()?)?;
    let (new_start, new_count) = start_and_count(parts.next()?.strip_prefix('+')?)?;
    Some(Hunk {
        old_count,
        new_start,
        new_count,
    })
}
