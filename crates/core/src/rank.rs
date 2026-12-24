use crate::{FunctionMetrics, Scan};
use serde::Serialize;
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

#[derive(Debug, Serialize)]
pub struct Finding {
    pub path: String,
    #[serde(flatten)]
    pub function: FunctionMetrics,
    /// Recent commits that touched the file.
    pub changes: u64,
    pub debt: u64,
    /// Debt weighted by how often people have to deal with it.
    pub cost: u64,
    /// A test file that appears to cover this one, judged by its name.
    pub test: Option<String>,
}

/// Functions over their limits, most costly first. Tests are left out.
pub fn rank(scan: &Scan, changes: &HashMap<&str, u64>, limits: &Limits) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    for file in scan.files.iter().filter(|f| !is_test(&f.path)) {
        let changes = changes.get(file.path.as_str()).copied().unwrap_or(0);
        for function in &file.functions {
            let debt = limits.debt(function);
            if debt > 0 {
                findings.push(Finding {
                    path: file.path.clone(),
                    function: function.clone(),
                    changes,
                    debt,
                    cost: debt * (changes + 1),
                    test: None,
                });
            }
        }
    }
    findings.sort_by(|a, b| {
        (b.cost, b.debt)
            .cmp(&(a.cost, a.debt))
            .then_with(|| (&a.path, a.function.line).cmp(&(&b.path, b.function.line)))
    });

    let tests: Vec<(&str, String)> = scan
        .files
        .iter()
        .filter(|f| is_test(&f.path))
        .map(|f| (f.path.as_str(), stem(&f.path).to_lowercase()))
        .collect();
    let mut known: HashMap<String, Option<String>> = HashMap::new();
    for finding in &mut findings {
        finding.test = known
            .entry(finding.path.clone())
            .or_insert_with_key(|path| {
                let subject = subject(path).to_lowercase();
                tests
                    .iter()
                    .find(|(_, test)| {
                        test.split(|c: char| !c.is_alphanumeric())
                            .any(|word| word == subject)
                            || test.trim_start_matches("test_").trim_end_matches("_test") == subject
                    })
                    .map(|(path, _)| path.to_string())
            })
            .clone();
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
