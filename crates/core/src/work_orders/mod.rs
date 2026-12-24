//! Turns debt into work orders: what to fix, why, how, and when it is done.

mod circular;
mod copied;
mod matching_tests;
mod rank;
mod tangled;
mod unused;

pub use rank::{Finding, cost, heat, rank};

use crate::{
    Assessment, CopyIndex, Coverage, DebtKind, History, Limits, Scan, Settings, Spot, Touch,
};
use matching_tests::TestFiles;
use serde::Serialize;

const TESTS_PASS: &str = "All tests pass";
const NO_NEW_DEBT: &str = "`codling check` shows no new debt";
const SAME_BEHAVIOR: &str = "Keep behavior the same and add no features";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WorkOrder {
    pub kind: DebtKind,
    pub path: String,
    pub line: usize,
    /// The function, or the import to remove for a cycle.
    pub name: String,
    pub why: Vec<String>,
    pub related: Vec<RelatedCode>,
    pub effort: Effort,
    /// A test file with a matching name. It may still not cover this.
    pub test: Option<String>,
    /// Share of lines the tests run, in percent, if there is a report.
    pub coverage: Option<u8>,
    pub plan: Vec<String>,
    pub done: Vec<String>,
    pub debt: u64,
    /// Only useful for comparing orders of the same kind.
    pub cost: u64,
}

/// Other code that is part of the problem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RelatedCode {
    pub path: String,
    pub line: usize,
    pub what: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Effort {
    S,
    M,
    L,
    XL,
}

impl Effort {
    /// By how many lines the work goes through.
    fn of(lines: usize) -> Self {
        match lines {
            0..=40 => Self::S,
            41..=150 => Self::M,
            151..=400 => Self::L,
            _ => Self::XL,
        }
    }
}

/// Work orders of each kind, most costly first.
#[derive(Debug, Default)]
pub struct WorkOrders {
    pub tangled: Vec<WorkOrder>,
    pub copied: Vec<WorkOrder>,
    pub circular: Vec<WorkOrder>,
    pub unused: Vec<WorkOrder>,
}

impl WorkOrders {
    pub fn new(
        scan: &Scan,
        assessment: &Assessment,
        history: &History,
        coverage: Option<&Coverage>,
        settings: &Settings,
    ) -> Self {
        let writer = OrderWriter {
            history,
            coverage,
            limits: settings.limits,
            tests: TestFiles::new(scan),
            copies: CopyIndex::new(scan),
        };
        let unused = assessment.unused_places();
        let mut orders = Self {
            tangled: rank(scan, history, &settings.limits)
                .iter()
                .filter(|f| !unused.contains(&(f.path.as_str(), f.function.line)))
                .map(|f| writer.tangled(f))
                .collect(),
            copied: assessment.copied.iter().map(|g| writer.copied(g)).collect(),
            circular: assessment
                .circular
                .iter()
                .map(|c| writer.circular(c))
                .collect(),
            unused: assessment.unused.iter().map(|s| writer.unused(s)).collect(),
        };
        for list in [&mut orders.copied, &mut orders.circular, &mut orders.unused] {
            list.sort_by(|a, b| (b.cost, &a.path, a.line).cmp(&(a.cost, &b.path, b.line)));
        }
        orders
    }

    pub fn of(&self, kind: DebtKind) -> &[WorkOrder] {
        match kind {
            DebtKind::Tangled => &self.tangled,
            DebtKind::Copied => &self.copied,
            DebtKind::Circular => &self.circular,
            DebtKind::Unused => &self.unused,
        }
    }

    /// The best of each kind takes turns, because nothing we can measure says
    /// how a cycle compares with a copy.
    pub fn in_turns(&self) -> Vec<&WorkOrder> {
        let longest = DebtKind::ALL.iter().map(|k| self.of(*k).len()).max();
        (0..longest.unwrap_or(0))
            .flat_map(|i| DebtKind::ALL.iter().filter_map(move |k| self.of(*k).get(i)))
            .collect()
    }
}

/// Everything needed to write work orders. Each kind has its own module.
struct OrderWriter<'a> {
    history: &'a History,
    coverage: Option<&'a Coverage>,
    limits: Limits,
    tests: TestFiles<'a>,
    copies: CopyIndex<'a>,
}

impl OrderWriter<'_> {
    fn coverage_of(&self, spot: Spot) -> Option<u8> {
        self.coverage?.of(spot.path, spot.function)
    }

    fn how_often_changed(&self, changes: usize, fixes: usize) -> String {
        format!(
            "changed in {changes} of the last {} commits, {fixes} of them fixes",
            self.history.commits
        )
    }
}

/// One touch per commit, newest first.
fn by_commit<'a>(touches: impl Iterator<Item = &'a Touch>) -> Vec<Touch> {
    let mut touches: Vec<Touch> = touches.copied().collect();
    touches.sort_by_key(|t| t.age);
    touches.dedup_by_key(|t| t.age);
    touches
}
