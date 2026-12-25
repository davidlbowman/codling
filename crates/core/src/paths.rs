//! What a path says about a file. Paths use `/` on every platform.

use crate::Language;
use rustc_hash::FxHashSet;

const TEST_DIRECTORIES: [&str; 8] = [
    "test",
    "tests",
    "__tests__",
    "testdata",
    "fixtures",
    "e2e",
    "mocks",
    "__mocks__",
];
const TEST_NAME_STARTS: [&str; 3] = ["test_", "tests.", "conftest."];
const TEST_NAME_PARTS: [&str; 7] = [
    "_test.",
    "_testing.",
    ".test.",
    ".test-d.",
    ".spec.",
    ".e2e.",
    ".fixture.",
];
const DEMO_DIRECTORIES: [&str; 8] = [
    "example",
    "examples",
    "playground",
    "playgrounds",
    "bench",
    "benches",
    "benchmark",
    "benchmarks",
];

/// Splits a path into its directory, which is empty at the root, and file name.
pub(crate) fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// The file name without its last extension.
pub(crate) fn stem(path: &str) -> &str {
    let (_, name) = split(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// Tests, demos and benchmarks. Their debt is not worth ranking.
pub fn is_test(path: &str) -> bool {
    let (directory, name) = split(path);
    directory
        .split('/')
        .any(|d| TEST_DIRECTORIES.contains(&d) || d.ends_with("testing"))
        || TEST_NAME_STARTS.iter().any(|s| name.starts_with(s))
        || TEST_NAME_PARTS.iter().any(|p| name.contains(p))
        || Language::all_rules().any(|r| r.test_paths.iter().any(|p| path.contains(p)))
        || is_demo(path)
}

pub(crate) fn is_demo(path: &str) -> bool {
    let (directory, _) = split(path);
    directory
        .split('/')
        .any(|d| DEMO_DIRECTORIES.contains(&d) || d.starts_with("template-"))
}

/// The closest directory above `path` that is a package, or `.` for the root.
pub(crate) fn package_of<'a>(path: &'a str, packages: &FxHashSet<&str>) -> &'a str {
    std::iter::successors(path.rsplit_once('/'), |(above, _)| above.rsplit_once('/'))
        .map(|(above, _)| above)
        .find(|above| packages.contains(above))
        .unwrap_or(".")
}
