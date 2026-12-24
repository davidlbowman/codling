//! What a codebase decided to do one way. Each standard is a file in
//! `standards/`, so adding or deleting that file adds or drops it.
//!
//! Going against one does not change power, because a standard is a choice and
//! debt is not.

mod library;
mod pattern;
mod rewrite;
mod standard;

pub use library::LIBRARY;
pub use rewrite::Rewritten;
pub use standard::{Standard, Way};

use crate::paths::is_test;
use crate::scan::{read_commit, read_disk};
use crate::source::parse;
use crate::{Language, Settings};
use serde::Serialize;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

pub const STANDARDS_DIRECTORY: &str = "standards";

/// Every standard of a codebase, by name.
#[derive(Debug, Default)]
pub struct Standards {
    pub all: Vec<Standard>,
}

/// A place that does a job in one of the ways a standard knows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Place {
    pub standard: String,
    pub way: String,
    pub path: String,
    pub line: usize,
}

/// How many places still go against a standard, in two versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StandardChange {
    pub standard: String,
    pub before: usize,
    pub after: usize,
}

impl Standards {
    pub fn read(root: &Path) -> io::Result<Self> {
        let files = standard_files(&root.join(STANDARDS_DIRECTORY))?;
        let read = |(name, text): (String, String)| Standard::parse(&name, &text);
        let all = files.into_iter().map(read).collect::<io::Result<_>>()?;
        Ok(Self { all })
    }

    pub fn find(&self, name: &str) -> Option<&Standard> {
        self.all.iter().find(|s| s.name == name)
    }

    /// Places in the files on disk, in order.
    pub fn places(&self, root: &Path, settings: &Settings) -> io::Result<Vec<Place>> {
        self.collect(|| read_disk(root, settings, |path, source| self.search(path, source)))
    }

    /// Places in a commit. The standards are still the current ones, so a new
    /// direction holds right away.
    pub fn places_in_commit(
        &self,
        root: &Path,
        commit: &str,
        settings: &Settings,
    ) -> io::Result<Vec<Place>> {
        self.collect(|| {
            read_commit(root, commit, settings, |path, source| {
                self.search(path, source)
            })
        })
    }

    /// Old code that can move to the chosen way without an agent, moved. Nothing
    /// is written.
    pub fn rewrite(
        &self,
        name: &str,
        root: &Path,
        settings: &Settings,
    ) -> io::Result<Vec<Rewritten>> {
        let Some(standard) = self.find(name) else {
            return Ok(Vec::new());
        };
        let files = read_disk(root, settings, |path, source| {
            let applies = standard.applies_to(path, is_test(path));
            let source = std::str::from_utf8(source).ok().filter(|_| applies)?;
            rewrite::rewrite(standard, path, source)
        })?;
        Ok(files.into_iter().flatten().collect())
    }

    /// Nothing is read if there are no standards.
    fn collect(
        &self,
        read: impl FnOnce() -> io::Result<Vec<Vec<Place>>>,
    ) -> io::Result<Vec<Place>> {
        if self.all.is_empty() {
            return Ok(Vec::new());
        }
        let mut places = read()?.concat();
        places.sort();
        Ok(places)
    }

    fn search(&self, path: &str, source: &[u8]) -> Vec<Place> {
        let Some(language) = Language::from_path(path) else {
            return Vec::new();
        };
        let in_tests = is_test(path);
        let applies = |standard: &&Standard| standard.applies_to(path, in_tests);
        let standards: Vec<&Standard> = self.all.iter().filter(applies).collect();
        if standards.is_empty() {
            return Vec::new();
        }
        let Some(tree) = parse(language, source) else {
            return Vec::new();
        };
        let places = standards.into_iter().flat_map(|standard| {
            let found = standard.find(path, tree.root_node(), language, source);
            found.into_iter().map(|(way, line)| Place {
                standard: standard.name.clone(),
                way: way.to_string(),
                path: path.to_string(),
                line,
            })
        });
        places.collect()
    }

    /// Standards with more or fewer old places than before. Counts, not places,
    /// so that moving code changes nothing.
    pub fn compare(&self, before: &[Place], after: &[Place]) -> Vec<StandardChange> {
        let count = |standard: &Standard, places: &[Place]| {
            let is_old = |p: &&Place| {
                p.standard == standard.name && standard.old_ways().any(|way| way.name == p.way)
            };
            places.iter().filter(is_old).count()
        };
        let changes = self.all.iter().map(|standard| StandardChange {
            standard: standard.name.clone(),
            before: count(standard, before),
            after: count(standard, after),
        });
        changes.filter(|c| c.before != c.after).collect()
    }
}

/// The file a standard is in.
pub fn standard_path(root: &Path, name: &str) -> PathBuf {
    root.join(STANDARDS_DIRECTORY).join(format!("{name}.toml"))
}

/// Names and contents of the standards in a directory, by name. Empty if there is
/// no such directory.
pub fn standard_files(directory: &Path) -> io::Result<BTreeMap<String, String>> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e),
    };
    let mut files = BTreeMap::new();
    for entry in entries {
        let path = entry?.path();
        let is_standard = path.extension().is_some_and(|e| e == "toml");
        if let Some(name) = path.file_stem().filter(|_| is_standard) {
            let name = name.to_string_lossy().into_owned();
            files.insert(name, std::fs::read_to_string(&path)?);
        }
    }
    Ok(files)
}
