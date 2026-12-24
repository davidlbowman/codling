use super::WorkOrder;
use super::{Effort, Finding, NO_NEW_DEBT, OrderWriter, RelatedCode, SAME_BEHAVIOR, TESTS_PASS};
use crate::{DebtKind, Spot};

/// Below this share of tested lines, a change needs more tests first.
const WELL_TESTED: u8 = 80;

/// One thing we measure, and how high it may be.
struct Gauge {
    what: &'static str,
    value: u64,
    limit: u64,
}

impl Gauge {
    fn is_over(&self) -> bool {
        self.value > self.limit
    }

    /// Fixing a huge function in one go is how things break.
    fn goal(&self, effort: Effort) -> u64 {
        match effort {
            Effort::S | Effort::M => self.limit,
            Effort::L | Effort::XL => self.limit.max(self.value / 2),
        }
    }
}

impl OrderWriter<'_> {
    pub(super) fn tangled(&self, finding: &Finding) -> WorkOrder {
        let f = &finding.function;
        let coverage = self.coverage_of(Spot {
            path: &finding.path,
            function: f,
        });
        let gauges = [
            (
                "complexity",
                f.tangle().into(),
                self.limits.complexity.into(),
            ),
            (
                "lines of code",
                f.own_lines as u64,
                self.limits.lines as u64,
            ),
            ("nesting", f.nesting.into(), self.limits.nesting.into()),
        ]
        .map(|(what, value, limit)| Gauge { what, value, limit });
        let related = self.near_copies(finding);
        let mut plan = vec![tests_first(&f.name, finding.test.as_deref(), coverage)];
        plan.extend(plan_steps(&gauges, !related.is_empty()));
        let effort = Effort::of(f.own_lines);
        WorkOrder {
            kind: DebtKind::Tangled,
            path: finding.path.clone(),
            line: f.line,
            name: f.name.clone(),
            why: vec![
                over_limits(&gauges),
                self.how_often_changed(finding.changes, finding.fixes),
            ],
            related,
            effort,
            test: finding.test.clone(),
            coverage,
            plan,
            done: vec![
                TESTS_PASS.into(),
                goals(&f.name, &gauges, effort),
                NO_NEW_DEBT.into(),
            ],
            debt: finding.debt,
            cost: finding.cost,
        }
    }

    fn near_copies(&self, finding: &Finding) -> Vec<RelatedCode> {
        self.copies
            .copies_of(&finding.path, finding.function.line)
            .into_iter()
            .map(|copy| RelatedCode {
                what: format!("{} ({}% alike)", copy.name, copy.similarity),
                path: copy.path,
                line: copy.line,
            })
            .collect()
    }
}

fn over_limits(gauges: &[Gauge]) -> String {
    let over: Vec<String> = gauges
        .iter()
        .filter(|g| g.is_over())
        .map(|g| format!("{} {} (limit {})", g.what, g.value, g.limit))
        .collect();
    over.join(", ")
}

fn goals(name: &str, [complexity, lines, nesting]: &[Gauge; 3], effort: Effort) -> String {
    format!(
        "{name} has complexity of at most {}, at most {} lines of code and nesting of at most {}",
        complexity.goal(effort),
        lines.goal(effort),
        nesting.goal(effort),
    )
}

fn tests_first(name: &str, test: Option<&str>, coverage: Option<u8>) -> String {
    match (coverage, test) {
        (Some(share), _) if share >= WELL_TESTED => {
            format!("Run the tests first. They cover {share}% of {name}")
        }
        (Some(share), _) => {
            format!("Add tests that pin what {name} does today. Only {share}% of it is tested")
        }
        (None, Some(test)) => {
            format!("Check whether {test} covers {name}, and add what is missing")
        }
        (None, None) => format!("Add tests that pin what {name} does today"),
    }
}

fn plan_steps([complexity, lines, nesting]: &[Gauge; 3], has_copies: bool) -> Vec<String> {
    let mut steps = Vec::new();
    if nesting.is_over() {
        steps.push("Flatten the nesting, for example with early returns".into());
    }
    if complexity.is_over() || lines.is_over() {
        steps.push("Extract steps that make sense on their own, not arbitrary pieces".into());
    }
    if has_copies {
        steps.push("Share the logic with its near copies, if they mean the same thing".into());
    }
    steps.push(SAME_BEHAVIOR.into());
    steps
}
