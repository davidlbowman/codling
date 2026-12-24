use super::matching_tests::TestFiles;
use crate::{FunctionMetrics, History, Limits, Scan, Touch, count_fixes};
use serde::Serialize;

/// After this many commits, a change counts half as much.
const HALF_LIFE: u64 = 250;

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

/// How often something changes, with newer commits counting more. One change
/// just now is 1000.
pub fn heat(touches: &[Touch]) -> u64 {
    let weights = touches
        .iter()
        .map(|t| 1000 * HALF_LIFE / (HALF_LIFE + t.age as u64));
    weights.sum()
}

/// How much a function's debt is likely to hurt: how often it changes, weighted
/// by how far it is over the limits.
///
/// `codling-eval` tests this against later bug fixes, so run it before and
/// after changing anything here. Whole numbers keep it exact everywhere.
pub fn cost(debt: u64, function: &[Touch], file: &[Touch]) -> u64 {
    // The constant keeps very bad functions in view when they are quiet.
    let heat = heat(function) + heat(file) / 10 + 500;
    (1000 + debt) * heat
}

/// Functions over their limits, most costly first. Tests are left out.
pub fn rank(scan: &Scan, history: &History, limits: &Limits) -> Vec<Finding> {
    let tests = TestFiles::new(scan);
    let mut findings: Vec<Finding> = scan
        .spots()
        .map(|spot| (spot, limits.tangled_debt(spot.function)))
        .filter(|(_, debt)| *debt > 0)
        .map(|(spot, debt)| {
            let touches = history.function(spot.path, &spot.function.name);
            let file_touches = history.file(spot.path);
            Finding {
                path: spot.path.to_string(),
                function: spot.function.clone(),
                changes: touches.len(),
                fixes: count_fixes(touches),
                file_changes: file_touches.len(),
                debt,
                cost: cost(debt, touches, file_touches),
                test: tests.matching(spot.path),
            }
        })
        .collect();
    findings.sort_by(|a, b| {
        (b.cost, b.debt, &a.path, a.function.line).cmp(&(a.cost, a.debt, &b.path, b.function.line))
    });
    findings
}
