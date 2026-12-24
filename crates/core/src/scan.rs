use crate::discover::{Source, discover};
use crate::history::{git, read_blobs};
use crate::links::words;
use crate::{FileMetrics, Language, Settings, measure};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::Path;
use std::sync::Arc;

/// Goes up whenever the shape or meaning of [`Scan`] changes.
pub const SCHEMA_VERSION: u32 = 4;

const MAX_BYTES: usize = 5 * 1024 * 1024;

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
    pub generated_words: Vec<Words>,
}

pub type Words = Vec<(u64, u32)>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub files: usize,
    pub lines: usize,
    pub functions: usize,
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

#[derive(Clone)]
enum Outcome {
    Measured(Arc<FileMetrics>),
    Generated(String, Words),
    TooLarge(String),
    Unreadable(String),
}

/// Scans the files as they are on disk now, with default settings.
pub fn scan(root: &Path) -> Scan {
    scan_with(root, &Settings::default()).expect("default settings are valid")
}

/// Scans the files as they are on disk now.
pub fn scan_with(root: &Path, settings: &Settings) -> io::Result<Scan> {
    let ignored = settings.ignored()?;
    let mut found = discover(root);
    found.sources.retain(|s| {
        !ignored
            .matched_path_or_any_parents(&s.relative, false)
            .is_ignore()
    });
    // Rayon keeps the sorted order when it collects.
    let outcomes: Vec<Outcome> = found.sources.into_par_iter().map(measure_file).collect();
    Ok(assemble(outcomes, found.packages, found.errors))
}

/// Scans commits without checking them out. Files that did not change between
/// commits are measured once.
#[derive(Default)]
pub struct Commits {
    /// By contents and path.
    measured: HashMap<(String, String), Outcome>,
}

impl Commits {
    pub fn scan(&mut self, root: &Path, commit: &str, settings: &Settings) -> io::Result<Scan> {
        let ignored = settings.ignored()?;
        let tree = git(root, &["ls-tree", "-r", "-z", commit, "--"], b"")?;
        let tree = String::from_utf8_lossy(&tree);
        let mut files: Vec<(String, String)> = Vec::new();
        let mut packages = Vec::new();
        // `<mode> blob <hash>\t<path>`
        for entry in tree.split('\0') {
            let Some((meta, path)) = entry.split_once('\t') else {
                continue;
            };
            let mut meta = meta.split(' ');
            let (Some(mode), Some("blob"), Some(hash)) = (meta.next(), meta.next(), meta.next())
            else {
                continue;
            };
            let is_link = mode == "120000";
            if is_link || crate::discover::is_left_out(path) {
                continue;
            }
            let (directory, name) = path.rsplit_once('/').unwrap_or(("", path));
            if crate::discover::is_manifest(name) {
                packages.push(directory.to_string());
            } else if Language::from_path(Path::new(path)).is_some()
                && !ignored.matched_path_or_any_parents(path, false).is_ignore()
            {
                files.push((hash.to_string(), path.to_string()));
            }
        }
        // The walk over the disk skips ignored files even if they are tracked.
        let left_out = git_ignored(root, &files)?;
        files.retain(|(_, path)| !left_out.contains(path));

        let missing: Vec<&(String, String)> = files
            .iter()
            .filter(|f| !self.measured.contains_key(f))
            .collect();
        let new: Vec<Vec<_>> = missing
            .par_chunks(200)
            .map(|chunk| {
                let hashes: Vec<&str> = chunk.iter().map(|(hash, _)| hash.as_str()).collect();
                let blobs = read_blobs(root, &hashes)?;
                Ok(chunk
                    .iter()
                    .map(|key| {
                        let outcome = match blobs.get(&key.0) {
                            Some(bytes) => measure_bytes(key.1.clone(), bytes),
                            None => Outcome::Unreadable(key.1.clone()),
                        };
                        ((*key).clone(), outcome)
                    })
                    .collect())
            })
            .collect::<io::Result<_>>()?;
        self.measured.extend(new.into_iter().flatten());

        files.sort_by(|a, b| a.1.cmp(&b.1));
        let outcomes = files.iter().map(|f| self.measured[f].clone()).collect();
        Ok(assemble(outcomes, packages, Vec::new()))
    }
}

fn git_ignored(root: &Path, files: &[(String, String)]) -> io::Result<HashSet<String>> {
    let paths: String = files.iter().map(|(_, path)| format!("{path}\0")).collect();
    let args = [
        "-c",
        "core.excludesFile=",
        "check-ignore",
        "--no-index",
        "-z",
        "--stdin",
    ];
    // It exits with 1 when nothing is ignored.
    let output = crate::history::git_or(root, &args, paths.as_bytes(), 1)?;
    let output = String::from_utf8_lossy(&output);
    Ok(output.split('\0').map(str::to_string).collect())
}

fn assemble(outcomes: Vec<Outcome>, packages: Vec<String>, errors: Vec<String>) -> Scan {
    let mut files = Vec::with_capacity(outcomes.len());
    let mut skipped = Skipped {
        unreadable: errors,
        ..Skipped::default()
    };
    let mut generated_words = Vec::new();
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

    let known: HashSet<&str> = packages.iter().map(String::as_str).collect();
    let mut totals = Totals::default();
    let mut by_package: BTreeMap<&str, Totals> = BTreeMap::new();
    for file in &files {
        for t in [
            &mut totals,
            by_package.entry(owner(&file.path, &known)).or_default(),
        ] {
            t.files += 1;
            t.lines += file.lines;
            t.functions += file.functions.len();
        }
    }
    let packages = by_package
        .into_iter()
        .map(|(path, totals)| PackageTotals {
            path: if path.is_empty() { "." } else { path }.to_string(),
            totals,
        })
        .collect();

    Scan {
        schema_version: SCHEMA_VERSION,
        codling_version: env!("CARGO_PKG_VERSION"),
        totals,
        packages,
        skipped,
        files,
        generated_words,
    }
}

/// The closest directory above `path` that is a package, or the root.
pub(crate) fn owner<'a>(path: &'a str, packages: &HashSet<&str>) -> &'a str {
    let mut directory = path;
    while let Some((above, _)) = directory.rsplit_once('/') {
        if packages.contains(above) {
            return above;
        }
        directory = above;
    }
    ""
}

fn measure_file(source: Source) -> Outcome {
    let Ok(bytes) = std::fs::read(&source.path) else {
        return Outcome::Unreadable(source.relative);
    };
    measure_bytes(source.relative, &bytes)
}

fn measure_bytes(path: String, bytes: &[u8]) -> Outcome {
    let Some(language) = Language::from_path(Path::new(&path)) else {
        return Outcome::Unreadable(path);
    };
    if is_generated(&path, bytes) {
        Outcome::Generated(path, words(bytes))
    } else if bytes.len() > MAX_BYTES {
        Outcome::TooLarge(path)
    } else {
        Outcome::Measured(Arc::new(measure(path, language, bytes)))
    }
}

/// Recognizes the usual generated-code markers and minified files.
pub(crate) fn is_generated(path: &str, bytes: &[u8]) -> bool {
    if path.ends_with(".min.js") {
        return true;
    }
    let marked = bytes
        .split(|b| *b == b'\n')
        // Markers often sit below a license header.
        .take(60)
        .map(|line| line.trim_ascii())
        .filter(|l| {
            l.starts_with(b"//")
                || l.starts_with(b"#")
                || l.starts_with(b"/*")
                || l.starts_with(b"*")
        })
        .any(|line| {
            let line = String::from_utf8_lossy(line);
            line.contains("@generated")
                || (line.contains("generated") && line.contains("DO NOT EDIT"))
        });
    let newlines = bytes.iter().filter(|b| **b == b'\n').count();
    marked || (bytes.len() > 10_000 && bytes.len() / (newlines + 1) > 500)
}
