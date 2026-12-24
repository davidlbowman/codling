use crate::Scan;
use crate::paths::{is_demo, is_test, split, stem};
use rustc_hash::FxHashMap;

/// Test files by what their name says they test.
pub(super) struct TestFiles<'a>(FxHashMap<String, &'a str>);

impl<'a> TestFiles<'a> {
    pub(super) fn new(scan: &'a Scan) -> Self {
        let mut by_subject = FxHashMap::default();
        let paths = scan.files.iter().map(|f| f.path.as_str());
        for path in paths.filter(|p| is_test(p) && !is_demo(p)) {
            by_subject.entry(tested_subject(path)).or_insert(path);
        }
        Self(by_subject)
    }

    /// A test file with a matching name. It may still not cover the file.
    pub(super) fn matching(&self, path: &str) -> Option<String> {
        let test = self.0.get(&subject(path).to_lowercase());
        test.map(std::string::ToString::to_string)
    }
}

/// `cart` for `test_cart.py`. Whole names only, because `base_command` says
/// nothing about `base`.
fn tested_subject(path: &str) -> String {
    let stem = stem(path).to_lowercase();
    [".test", ".spec", "_test"]
        .iter()
        .find_map(|end| stem.strip_suffix(end))
        .or_else(|| stem.strip_prefix("test_"))
        .unwrap_or(&stem)
        .to_string()
}

/// What a file is about. Names like `index` only make sense with their folder.
fn subject(path: &str) -> &str {
    match stem(path) {
        "index" | "mod" | "lib" | "main" | "__init__" => {
            let (directory, _) = split(path);
            split(directory).1
        }
        stem => stem,
    }
}
