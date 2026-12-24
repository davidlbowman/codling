//! Measures every file in a directory or commit.

mod commits;
mod discover;
mod generated;

pub use commits::CommitScanner;
pub(crate) use commits::read_commit;
pub(crate) use generated::is_generated;

use crate::paths::{is_test, package_of};
use crate::source::{WordCounts, count_words};
use crate::{FileMetrics, FunctionMetrics, Language, Settings, measure};
use discover::{Discovered, Source, discover};
use rayon::prelude::*;
use rustc_hash::FxHashSet;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::sync::Arc;

/// Goes up whenever the shape or meaning of [`Scan`] changes.
pub const SCHEMA_VERSION: u32 = 7;

const MAX_FILE_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Scan {
    pub schema_version: u32,
    pub codling_version: &'static str,
    pub totals: Totals,
    pub packages: Vec<PackageTotals>,
    pub skipped: Skipped,
    pub files: Vec<Arc<FileMetrics>>,
    /// Words in generated files, because they can call code people wrote.
    #[serde(skip)]
    pub(crate) generated_words: Vec<WordCounts>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub files: usize,
    pub lines: usize,
    pub functions: usize,
}

impl Totals {
    fn add(&mut self, file: &FileMetrics) {
        self.files += 1;
        self.lines += file.lines;
        self.functions += file.functions.len();
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct PackageTotals {
    /// Directory of the package, or `.` for the root.
    pub path: String,
    #[serde(flatten)]
    pub totals: Totals,
}

/// Paths that were left out, by reason.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub generated: Vec<String>,
    pub too_large: Vec<String>,
    pub unreadable: Vec<String>,
}

/// One function, and the file it is in.
#[derive(Clone, Copy, Debug)]
pub struct Spot<'a> {
    pub path: &'a str,
    pub function: &'a FunctionMetrics,
}

impl Scan {
    /// Every function that is not part of a test.
    pub(crate) fn spots(&self) -> impl Iterator<Item = Spot<'_>> {
        let files = self.files.iter().filter(|f| !is_test(&f.path));
        files.flat_map(|file| {
            let functions = file.functions.iter().filter(|f| !f.is_test);
            functions.map(|function| Spot {
                path: &file.path,
                function,
            })
        })
    }
}

/// Scans the files as they are on disk now, with default settings.
pub fn scan(root: &Path) -> Scan {
    scan_with(root, &Settings::default()).expect("default settings are valid")
}

/// Scans the files as they are on disk now.
pub fn scan_with(root: &Path, settings: &Settings) -> io::Result<Scan> {
    let found = discover_wanted(root, settings)?;
    // Rayon keeps the sorted order when it collects.
    let outcomes: Vec<Outcome> = found.sources.into_par_iter().map(measure_file).collect();
    Ok(assemble(outcomes, found.packages, found.errors))
}

fn discover_wanted(root: &Path, settings: &Settings) -> io::Result<Discovered> {
    let ignored = settings.ignored_paths()?;
    let mut found = discover(root);
    found.sources.retain(|s| !ignored.matches(&s.relative));
    Ok(found)
}

/// Calls `read` with the path and contents of every file that people wrote. Also
/// returns the directories of packages.
pub(crate) fn read_disk<T: Send>(
    root: &Path,
    settings: &Settings,
    read: impl Fn(&str, &[u8]) -> T + Sync,
) -> io::Result<(Vec<T>, Vec<String>)> {
    let found = discover_wanted(root, settings)?;
    let results = found.sources.par_iter().filter_map(|source| {
        // A scan already reports files that cannot be read.
        let bytes = std::fs::read(&source.path).ok()?;
        is_handwritten(&source.relative, &bytes).then(|| read(&source.relative, &bytes))
    });
    Ok((results.collect(), found.packages))
}

fn is_handwritten(path: &str, bytes: &[u8]) -> bool {
    bytes.len() <= MAX_FILE_BYTES && !is_generated(path, bytes)
}

/// What came of trying to measure a file.
#[derive(Clone)]
enum Outcome {
    Measured(Arc<FileMetrics>),
    Generated(String, WordCounts),
    TooLarge(String),
    Unreadable(String),
}

fn measure_file(source: Source) -> Outcome {
    match std::fs::read(&source.path) {
        Ok(bytes) => measure_bytes(source.relative, &bytes),
        Err(_) => Outcome::Unreadable(source.relative),
    }
}

fn measure_bytes(path: String, bytes: &[u8]) -> Outcome {
    let Some(language) = Language::from_path(&path) else {
        return Outcome::Unreadable(path);
    };
    if is_generated(&path, bytes) {
        Outcome::Generated(path, count_words(bytes))
    } else if bytes.len() > MAX_FILE_BYTES {
        Outcome::TooLarge(path)
    } else {
        Outcome::Measured(Arc::new(measure(path, language, bytes)))
    }
}

fn assemble(outcomes: Vec<Outcome>, packages: Vec<String>, unreadable: Vec<String>) -> Scan {
    let mut files = Vec::with_capacity(outcomes.len());
    let mut generated_words = Vec::new();
    let mut skipped = Skipped {
        unreadable,
        ..Skipped::default()
    };
    for outcome in outcomes {
        match outcome {
            Outcome::Measured(file) => files.push(file),
            Outcome::Generated(path, words) => {
                skipped.generated.push(path);
                generated_words.push(words);
            }
            Outcome::TooLarge(path) => skipped.too_large.push(path),
            Outcome::Unreadable(path) => skipped.unreadable.push(path),
        }
    }

    let mut totals = Totals::default();
    for file in &files {
        totals.add(file);
    }
    Scan {
        schema_version: SCHEMA_VERSION,
        codling_version: env!("CARGO_PKG_VERSION"),
        totals,
        packages: package_totals(&files, &packages),
        skipped,
        files,
        generated_words,
    }
}

fn package_totals(files: &[Arc<FileMetrics>], packages: &[String]) -> Vec<PackageTotals> {
    let packages: FxHashSet<&str> = packages.iter().map(String::as_str).collect();
    let mut by_package: BTreeMap<&str, Totals> = BTreeMap::new();
    for file in files {
        let package = package_of(&file.path, &packages);
        by_package.entry(package).or_default().add(file);
    }
    by_package
        .into_iter()
        .map(|(path, totals)| PackageTotals {
            path: path.to_string(),
            totals,
        })
        .collect()
}
