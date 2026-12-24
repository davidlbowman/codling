use crate::{FunctionMetrics, History, Scan, Touch};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// What a function may reach before it counts as debt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub complexity: u32,
    /// Lines of code. Only counts against functions that also branch.
    pub lines: usize,
    pub nesting: u32,
}

/// A function up to this complex is a list of steps or settings. It can be long
/// and still easy to follow, and splitting it up rarely helps.
const PLAIN: u32 = 5;

impl Default for Limits {
    fn default() -> Self {
        Self {
            complexity: 12,
            lines: 60,
            nesting: 4,
        }
    }
}

impl Limits {
    /// How far a function goes over its limits, in thousandths of a limit.
    /// Whole numbers keep results identical on every machine.
    pub fn debt(&self, f: &FunctionMetrics) -> u64 {
        let over = |value: u64, limit: u64| (value * 1000 / limit.max(1)).saturating_sub(1000);
        let length = if f.tangle() > PLAIN {
            over(f.own_lines as u64, self.lines as u64)
        } else {
            0
        };
        over(f.tangle().into(), self.complexity.into())
            + length
            + over(f.nesting.into(), self.nesting.into())
    }
}

/// A function over its limits.
#[derive(Debug, Serialize)]
pub struct Finding {
    pub path: String,
    #[serde(flatten)]
    pub function: FunctionMetrics,
    /// Recent commits that changed this function.
    pub changes: usize,
    /// How many of those say they fixed something.
    pub fixes: usize,
    /// Recent commits that touched the file.
    pub file_changes: usize,
    /// How far it is over the limits, in thousandths of a limit.
    pub debt: u64,
    /// What the ranking is based on. Only useful for comparing findings.
    pub cost: u64,
    /// A test file with a matching name. It may still not cover this function.
    pub test: Option<String>,
}

/// After this many commits, a change counts half as much.
const HALF: u64 = 250;

/// How much a function's debt is likely to hurt: how often it changes, with
/// newer commits counting more, weighted by how far it is over the limits.
///
/// `codling-eval` tests this against later bug fixes, so run it before and
/// after changing anything here. Whole numbers keep it exact everywhere.
pub fn cost(debt: u64, function: &[Touch], file: &[Touch]) -> u64 {
    let heat = |touches: &[Touch]| -> u64 {
        let weights = touches.iter().map(|t| 1000 * HALF / (HALF + t.age as u64));
        weights.sum()
    };
    // The constant ranks functions without history by their debt.
    let heat = heat(function) + heat(file) / 10 + 100;
    // The square root stops one enormous function from drowning out the rest.
    ((1000 + debt) * 1000).isqrt() * heat
}

/// Functions over their limits, most costly first. Tests are left out.
pub fn rank(scan: &Scan, history: &History, limits: &Limits) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    for file in scan.files.iter().filter(|f| !is_test(&f.path)) {
        let file_touches = history.file(&file.path);
        for function in file.functions.iter().filter(|f| !f.is_test) {
            let debt = limits.debt(function);
            if debt == 0 {
                continue;
            }
            let touches = history.function(&file.path, &function.name);
            findings.push(Finding {
                path: file.path.clone(),
                function: function.clone(),
                changes: touches.len(),
                fixes: touches.iter().filter(|t| t.fix).count(),
                file_changes: file_touches.len(),
                debt,
                cost: cost(debt, touches, file_touches),
                test: None,
            });
        }
    }
    findings.sort_by(|a, b| {
        (b.cost, b.debt)
            .cmp(&(a.cost, a.debt))
            .then_with(|| (&a.path, a.function.line).cmp(&(&b.path, b.function.line)))
    });

    let tests = tests_by_subject(scan);
    for finding in &mut findings {
        finding.test = test_for(&tests, &finding.path);
    }
    findings
}

/// Test files by what their name says they test.
pub(crate) fn tests_by_subject(scan: &Scan) -> HashMap<String, &str> {
    let mut tests: HashMap<String, &str> = HashMap::new();
    let files = scan.files.iter();
    for file in files.filter(|f| is_test(&f.path) && !is_demo(&f.path)) {
        let stem = stem(&file.path).to_lowercase();
        // Whole names only: `base_command` says nothing about `base`.
        let bare = [".test", ".spec", "_test"]
            .iter()
            .find_map(|end| stem.strip_suffix(end))
            .or_else(|| stem.strip_prefix("test_"))
            .unwrap_or(&stem);
        tests.entry(bare.to_string()).or_insert(&file.path);
    }
    tests
}

pub(crate) fn test_for(tests: &HashMap<String, &str>, path: &str) -> Option<String> {
    let found = tests.get(&subject(path).to_lowercase());
    found.map(|t| t.to_string())
}

/// Tests, demos and benchmarks. Their debt is not worth ranking.
pub fn is_test(path: &str) -> bool {
    let (directories, name) = path.rsplit_once('/').unwrap_or(("", path));
    directories.split('/').any(|d| {
        matches!(
            d,
            "test"
                | "tests"
                | "__tests__"
                | "testdata"
                | "fixtures"
                | "e2e"
                | "mocks"
                | "__mocks__"
        ) || d.ends_with("testing")
    }) || name.starts_with("test_")
        || name.starts_with("tests.")
        || name.contains("_test.")
        || name.contains("_testing.")
        || name.contains(".test.")
        || name.contains(".spec.")
        || name.contains(".fixture.")
        || is_demo(path)
}

fn is_demo(path: &str) -> bool {
    let (directories, _) = path.rsplit_once('/').unwrap_or(("", path));
    directories.split('/').any(|d| {
        matches!(
            d,
            "example"
                | "examples"
                | "playground"
                | "playgrounds"
                | "bench"
                | "benches"
                | "benchmark"
                | "benchmarks"
        ) || d.starts_with("template-")
    })
}

fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// What a file is about. Names like `index` only make sense with their folder.
fn subject(path: &str) -> &str {
    match stem(path) {
        "index" | "mod" | "lib" | "main" | "__init__" => path.rsplit('/').nth(1).unwrap_or(""),
        stem => stem,
    }
}
