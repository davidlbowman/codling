//! Which file an import means, in languages that search directories for it.
//!
//! Paths of files in the codebase are their directories, from its root. They start
//! with an empty part, so that they are never mistaken for one from elsewhere.

use super::names::{Modules, Path};
use crate::paths::{is_test, split, stem};
use rustc_hash::FxHashMap;

/// Directories that imports could be searched in, because they are no package.
#[derive(Default)]
pub(super) struct SearchPath {
    /// By what is directly in them.
    directories: FxHashMap<String, Vec<Path>>,
}

impl SearchPath {
    pub(super) fn new(modules: &Modules) -> Self {
        let mut directories: FxHashMap<String, Vec<Path>> = FxHashMap::default();
        let mut searched: Vec<_> = modules.iter().filter(|(_, m)| !m.is_package).collect();
        searched.sort_by_key(|(path, _)| *path);
        for (path, module) in searched {
            for name in &module.files {
                directories
                    .entry(name.clone())
                    .or_default()
                    .push(path.clone());
            }
        }
        Self { directories }
    }

    /// The module that a file is.
    pub(super) fn module(file: &str, own_file: &str) -> Path {
        let around = split(file).0.split('/').filter(|part| !part.is_empty());
        let name = Some(stem(file)).filter(|name| *name != own_file);
        let parts = std::iter::once("").chain(around).chain(name);
        parts.map(str::to_string).collect()
    }

    /// Where `path` leads from a module. The closest directory around it wins, and
    /// then the only package in the codebase that is called that. Stays as it is if
    /// it is from elsewhere.
    pub(super) fn find(&self, modules: &Modules, from: &[String], path: &[String]) -> Path {
        let Some(directories) = self.directories.get(&path[0]) else {
            return path.to_vec();
        };
        let is_around = |directory: &&Path| {
            from.starts_with(directory) && is_there(modules, directory, from, path)
        };
        let closest = directories.iter().filter(is_around).max_by_key(|d| d.len());
        if let Some(closest) = closest {
            return [closest, path].concat();
        }
        let is_package = |directory: &&Path| {
            let package = [directory.as_slice(), &path[..1]].concat();
            modules.get(&package).is_some_and(|m| m.is_package) && !is_for_tests(&package)
        };
        let mut packages = directories.iter().filter(is_package);
        match (packages.next(), packages.next()) {
            (None, _) => path.to_vec(),
            (Some(only), None) => [only, path].concat(),
            // Nobody can tell which, so it leads nowhere.
            _ => [&[String::new(), String::new()], path].concat(),
        }
    }
}

/// Does a directory have what `path` starts with? One without code of its own only
/// counts if the next part is there too, because it can have the name of a library.
fn is_there(modules: &Modules, directory: &Path, from: &[String], path: &[String]) -> bool {
    let found = [directory.as_slice(), &path[..1]].concat();
    let Some(module) = modules.get(&found) else {
        return false;
    };
    // A file does not import itself.
    let is_itself = found == from && !module.is_package;
    let has_next = || path.get(1).is_some_and(|next| module.files.contains(next));
    !is_itself && (module.is_file || has_next())
}

fn is_for_tests(module: &[String]) -> bool {
    is_test(&format!("{}/", module[1..].join("/")))
}
