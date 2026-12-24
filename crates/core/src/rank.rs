use crate::{FunctionMetrics, Scan};
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::HashMap;

/// What a function may reach before it counts as debt.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Limits {
    pub complexity: u32,
    pub lines: usize,
    pub nesting: u32,
}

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
        over(f.complexity.into(), self.complexity.into())
            + over(f.lines as u64, self.lines as u64)
            + over(f.nesting.into(), self.nesting.into())
    }
}

/// Everything over its limits in one file, worst function first.
#[derive(Debug, Serialize)]
pub struct Finding {
    pub path: String,
    pub lines: usize,
    /// Recent commits that touched the file.
    pub changes: u64,
    /// Total debt, in thousandths of a limit.
    pub debt: u64,
    pub cost: u64,
    pub functions: Vec<FunctionMetrics>,
    /// A test file with a matching name. It may still not cover this file.
    pub test: Option<String>,
}

/// How much a file's debt is likely to hurt: recent changes per line, weighted
/// by debt. `codling-eval` tests this against later bug fixes, so run it before
/// and after changing this formula.
pub fn cost(lines: usize, changes: u64, debt: u64) -> u64 {
    (1000 + debt) * changes * 1000 / lines.max(1) as u64
}

/// Files with functions over their limits, most costly first, without tests.
pub fn rank(scan: &Scan, changes: &HashMap<&str, u64>, limits: &Limits) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    for file in scan.files.iter().filter(|f| !is_test(&f.path)) {
        let mut functions: Vec<FunctionMetrics> = file
            .functions
            .iter()
            .filter(|f| limits.debt(f) > 0)
            .cloned()
            .collect();
        if functions.is_empty() {
            continue;
        }
        functions.sort_by_key(|f| (Reverse(limits.debt(f)), f.line));
        let changes = changes.get(file.path.as_str()).copied().unwrap_or(0);
        let debt = functions.iter().map(|f| limits.debt(f)).sum();
        findings.push(Finding {
            path: file.path.clone(),
            lines: file.lines,
            changes,
            debt,
            cost: cost(file.lines, changes, debt),
            functions,
            test: None,
        });
    }
    findings.sort_by(|a, b| {
        (b.cost, b.debt)
            .cmp(&(a.cost, a.debt))
            .then_with(|| a.path.cmp(&b.path))
    });

    let mut tests: HashMap<String, &str> = HashMap::new();
    for file in scan.files.iter().filter(|f| is_test(&f.path)) {
        let stem = stem(&file.path).to_lowercase();
        // Whole names only: `base_command` says nothing about `base`.
        let bare = [".test", ".spec", "_test"]
            .iter()
            .find_map(|end| stem.strip_suffix(end))
            .or_else(|| stem.strip_prefix("test_"))
            .unwrap_or(&stem);
        tests.entry(bare.to_string()).or_insert(&file.path);
    }
    for finding in &mut findings {
        let subject = subject(&finding.path).to_lowercase();
        finding.test = tests.get(&subject).map(|t| t.to_string());
    }
    findings
}

pub fn is_test(path: &str) -> bool {
    let (directories, name) = path.rsplit_once('/').unwrap_or(("", path));
    directories.split('/').any(|d| {
        matches!(
            d,
            "test" | "tests" | "__tests__" | "testing" | "testdata" | "fixtures" | "e2e"
        )
    }) || name.starts_with("test_")
        || name.starts_with("tests.")
        || name.contains("_test.")
        || name.contains(".test.")
        || name.contains(".spec.")
        || name.contains(".fixture.")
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
