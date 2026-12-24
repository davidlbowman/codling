//! Works out which file an import means.

use crate::languages::ImportStyle;
use crate::{FileMetrics, Import, Scan};
use rustc_hash::FxHashMap;

/// TypeScript sources import each other by their compiled names.
const COMPILED_EXTENSIONS: [(&str, &str); 4] = [
    (".js", ".ts"),
    (".js", ".tsx"),
    (".mjs", ".mts"),
    (".jsx", ".tsx"),
];
const SCRIPT_EXTENSIONS: [&str; 9] = [
    "ts", "tsx", "mts", "js", "jsx", "mjs", "cjs", "vue", "svelte",
];

/// A file that is imported, by index, and what is taken from it.
pub(super) type Target = (usize, Vec<String>);

pub(super) struct ModuleIndex<'a> {
    files: FxHashMap<&'a str, usize>,
    /// Python files by module name, such as `shop.cart`.
    python: FxHashMap<String, usize>,
}

impl<'a> ModuleIndex<'a> {
    pub(super) fn new(scan: &'a Scan) -> Self {
        let paths = scan.files.iter().map(|f| f.path.as_str());
        let files: FxHashMap<&str, usize> = paths.zip(0..).collect();
        let mut python = FxHashMap::default();
        let mut python_files: Vec<_> = files.iter().filter(|(p, _)| p.ends_with(".py")).collect();
        python_files.sort();
        for (path, file) in python_files {
            let name = python_name(path, |directory| {
                files.contains_key(format!("{directory}/__init__.py").as_str())
            });
            python.entry(name).or_insert(*file);
        }
        Self { files, python }
    }

    /// One import can load several files, or none that we know.
    pub(super) fn targets(&self, file: &FileMetrics, import: &Import) -> Vec<Target> {
        match file.language.rules().map(|rules| rules.import_style) {
            Some(ImportStyle::Module) => {
                let targets = self.python_targets(&file.path, import);
                targets.unwrap_or_default()
            }
            Some(ImportStyle::Path) => {
                let target = self.script_target(&file.path, &import.from);
                target
                    .map(|file| (file, import.names.clone()))
                    .into_iter()
                    .collect()
            }
            None => Vec::new(),
        }
    }

    /// Resolves `./x` the way bundlers do. Aliases from settings are not known.
    fn script_target(&self, importer: &str, from: &str) -> Option<usize> {
        if !from.starts_with('.') {
            return None;
        }
        let mut parts: Vec<&str> = importer.split('/').collect();
        parts.pop();
        for part in from.split('/') {
            match part {
                "." | "" => {}
                ".." => {
                    parts.pop()?;
                }
                part => parts.push(part),
            }
        }
        let base = parts.join("/");
        let sources = COMPILED_EXTENSIONS.iter().filter_map(|(compiled, source)| {
            let stem = base.strip_suffix(compiled)?;
            Some(format!("{stem}{source}"))
        });
        let with_extension = SCRIPT_EXTENSIONS.iter().map(|e| format!("{base}.{e}"));
        let indexes = SCRIPT_EXTENSIONS
            .iter()
            .map(|e| format!("{base}/index.{e}"));
        std::iter::once(base.clone())
            .chain(sources)
            .chain(with_extension)
            .chain(indexes)
            .find_map(|path| self.files.get(path.as_str()).copied())
    }

    fn python_targets(&self, importer: &str, import: &Import) -> Option<Vec<Target>> {
        let module = self.absolute_name(importer, &import.from)?;
        let mut targets = Vec::new();
        let mut rest = Vec::new();
        for name in &import.names {
            // `from shop import cart` can mean the module `shop/cart.py`.
            match self.python.get(&format!("{module}.{name}")) {
                Some(file) => targets.push((*file, vec![name.clone()])),
                None => rest.push(name.clone()),
            }
        }
        if import.names.is_empty() || !rest.is_empty() {
            targets.extend(self.python.get(&module).map(|file| (*file, rest)));
        }
        Some(targets)
    }

    /// `shop.price` for `.price`, when imported from `shop/cart.py`.
    fn absolute_name(&self, importer: &str, from: &str) -> Option<String> {
        let relative = from.trim_start_matches('.');
        let dots = from.len() - relative.len();
        if dots == 0 {
            return Some(relative.to_string());
        }
        let own_name = self.own_python_name(importer)?;
        let mut parts: Vec<&str> = own_name.split('.').collect();
        let up = dots - usize::from(importer.ends_with("__init__.py"));
        parts.truncate(parts.len().saturating_sub(up));
        if !relative.is_empty() {
            parts.push(relative);
        }
        Some(parts.join("."))
    }

    /// The longest suffix of the path that is a known module.
    fn own_python_name(&self, path: &str) -> Option<String> {
        let name = python_stem(path).replace('/', ".");
        std::iter::successors(Some(name.as_str()), |n| Some(n.split_once('.')?.1))
            .find(|n| self.python.contains_key(*n))
            .map(str::to_string)
    }
}

/// `shop/cart` for `shop/cart.py`, and `shop` for `shop/__init__.py`.
fn python_stem(path: &str) -> &str {
    path.trim_end_matches(".py").trim_end_matches("/__init__")
}

/// A module's name starts at the highest directory that is a package.
fn python_name(path: &str, is_package: impl Fn(&str) -> bool) -> String {
    let path = python_stem(path);
    let start_of_last_part = |path: &str| path.rfind('/').map_or(0, |i| i + 1);
    let mut start = start_of_last_part(path);
    while start > 0 && is_package(&path[..start - 1]) {
        start = start_of_last_part(&path[..start - 1]);
    }
    path[start..].replace('/', ".")
}
