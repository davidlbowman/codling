//! Finds source files on disk.

use crate::Language;
use crate::paths::split;
use ignore::{DirEntry, WalkBuilder, WalkState};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const VENDORED: [&str; 4] = ["node_modules", "vendor", "third_party", "__pycache__"];

pub(super) struct Source {
    pub path: PathBuf,
    /// Relative to the scanned directory, with `/` on every platform.
    pub relative: String,
}

#[derive(Default)]
pub(super) struct Discovered {
    pub sources: Vec<Source>,
    /// Directories that hold a package manifest. The root is an empty string.
    pub packages: Vec<String>,
    pub errors: Vec<String>,
}

pub(super) fn discover(root: &Path) -> Discovered {
    let found = Mutex::new(Discovered::default());
    WalkBuilder::new(root)
        // Personal ignore files would make results differ between machines.
        .git_global(false)
        .git_exclude(false)
        .parents(false)
        .require_git(false)
        .filter_entry(|e| e.depth() == 0 || !(is_vendored(e) || is_other_repo(e)))
        .build_parallel()
        .run(|| {
            Box::new(|entry| {
                match entry {
                    Ok(entry) => add(root, &entry, &found),
                    Err(error) => found.lock().unwrap().errors.push(error.to_string()),
                }
                WalkState::Continue
            })
        });

    let mut found = found.into_inner().unwrap();
    found.sources.sort_by(|a, b| a.relative.cmp(&b.relative));
    found.packages.sort();
    found.packages.dedup();
    found.errors.sort();
    found
}

fn is_vendored(entry: &DirEntry) -> bool {
    entry.file_type().is_some_and(|t| t.is_dir())
        && VENDORED.iter().any(|v| entry.file_name() == *v)
}

/// Submodules and repos within this one. Commits do not include their files
/// either.
fn is_other_repo(entry: &DirEntry) -> bool {
    entry.file_type().is_some_and(|t| t.is_dir()) && entry.path().join(".git").exists()
}

fn add(root: &Path, entry: &DirEntry, found: &Mutex<Discovered>) {
    if !entry.file_type().is_some_and(|t| t.is_file()) {
        return;
    }
    let path = entry.path();
    if entry.file_name().to_str().is_some_and(is_manifest) {
        let directory = relative(root, path.parent().unwrap_or(root));
        found.lock().unwrap().packages.push(directory);
    } else if Language::from_path(path).is_some() {
        let source = Source {
            relative: relative(root, path),
            path: path.to_path_buf(),
        };
        found.lock().unwrap().sources.push(source);
    }
}

pub(super) fn is_manifest(name: &str) -> bool {
    let is_named = |manifest: &&str| {
        name == *manifest || manifest.starts_with('.') && name.ends_with(manifest)
    };
    Language::all_rules().any(|rules| rules.manifests.iter().any(is_named))
}

/// Is any part of this path hidden, or a directory of code from elsewhere?
pub(super) fn is_left_out(path: &str) -> bool {
    let (directory, _) = split(path);
    path.split('/').any(|part| part.starts_with('.'))
        || directory.split('/').any(|d| VENDORED.contains(&d))
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
