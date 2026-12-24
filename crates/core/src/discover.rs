use crate::Language;
use ignore::{WalkBuilder, WalkState};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MANIFESTS: [&str; 4] = ["package.json", "Cargo.toml", "go.mod", "pyproject.toml"];
const VENDORED: [&str; 4] = ["node_modules", "vendor", "third_party", "__pycache__"];

pub(crate) struct Source {
    pub path: PathBuf,
    /// Relative to the scanned directory, with `/` on every platform.
    pub relative: String,
}

#[derive(Default)]
pub(crate) struct Discovered {
    pub sources: Vec<Source>,
    /// Directories that hold a package manifest. The root is an empty string.
    pub packages: Vec<String>,
    pub errors: Vec<String>,
}

pub(crate) fn discover(root: &Path) -> Discovered {
    let found = Mutex::new(Discovered::default());
    WalkBuilder::new(root)
        // Personal ignore files would make results differ between machines.
        .git_global(false)
        .git_exclude(false)
        .parents(false)
        .require_git(false)
        .filter_entry(|e| {
            let is_dir = e.file_type().is_some_and(|t| t.is_dir());
            !(e.depth() > 0 && is_dir && VENDORED.iter().any(|v| e.file_name() == *v))
        })
        .build_parallel()
        .run(|| {
            Box::new(|entry| {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(error) => {
                        found.lock().unwrap().errors.push(error.to_string());
                        return WalkState::Continue;
                    }
                };
                if !entry.file_type().is_some_and(|t| t.is_file()) {
                    return WalkState::Continue;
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

pub(crate) fn is_manifest(name: &str) -> bool {
    MANIFESTS.contains(&name)
}

/// Is any part of this path hidden, or a directory of code from elsewhere?
pub(crate) fn is_left_out(path: &str) -> bool {
    let (directories, _) = path.rsplit_once('/').unwrap_or(("", path));
    path.split('/').any(|part| part.starts_with('.'))
        || directories.split('/').any(|d| VENDORED.contains(&d))
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}
