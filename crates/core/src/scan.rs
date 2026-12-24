use crate::discover::{Source, discover};
use crate::{FileMetrics, measure};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// Goes up whenever the shape or meaning of [`Scan`] changes.
pub const SCHEMA_VERSION: u32 = 1;

const MAX_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Scan {
    pub schema_version: u32,
    pub codling_version: &'static str,
    pub totals: Totals,
    pub packages: Vec<PackageTotals>,
    pub skipped: Skipped,
    pub files: Vec<FileMetrics>,
}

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

enum Outcome {
    Measured(FileMetrics),
    Generated(String),
    TooLarge(String),
    Unreadable(String),
}

pub fn scan(root: &Path) -> Scan {
    let found = discover(root);
    // Rayon keeps the sorted order when it collects.
    let outcomes: Vec<Outcome> = found.sources.into_par_iter().map(measure_file).collect();

    let mut files = Vec::with_capacity(outcomes.len());
    let mut skipped = Skipped {
        unreadable: found.errors,
        ..Skipped::default()
    };
    for outcome in outcomes {
        match outcome {
            Outcome::Measured(file) => files.push(file),
            Outcome::Generated(path) => skipped.generated.push(path),
            Outcome::TooLarge(path) => skipped.too_large.push(path),
            Outcome::Unreadable(path) => skipped.unreadable.push(path),
        }
    }

    let known: HashSet<&str> = found.packages.iter().map(String::as_str).collect();
    let mut totals = Totals::default();
    let mut packages: BTreeMap<&str, Totals> = BTreeMap::new();
    for file in &files {
        for t in [
            &mut totals,
            packages.entry(owner(&file.path, &known)).or_default(),
        ] {
            t.files += 1;
            t.lines += file.lines;
            t.functions += file.functions.len();
        }
    }
    let packages = packages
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
    }
}

/// The closest directory above `path` that is a package, or the root.
fn owner<'a>(path: &'a str, packages: &HashSet<&str>) -> &'a str {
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
    if is_generated(&source.relative, &bytes) {
        Outcome::Generated(source.relative)
    } else if bytes.len() > MAX_BYTES {
        Outcome::TooLarge(source.relative)
    } else {
        Outcome::Measured(measure(source.relative, source.language, &bytes))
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
