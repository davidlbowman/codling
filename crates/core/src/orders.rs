//! Turns debt into work orders: what to fix, why, how, and when it is done.

use crate::{
    Assessment, Copies, Coverage, Cycle, Group, History, Kind, Limits, Scan, Settings, Touch, cost,
    length_debt, rank, test_for, tests_by_subject,
};
use serde::Serialize;

/// Below this share of tested lines, a change needs more tests first.
const TESTED: u8 = 80;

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

/// Other code that is part of the problem.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Place {
    pub path: String,
    pub line: usize,
    pub what: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Order {
    pub kind: Kind,
    pub path: String,
    pub line: usize,
    /// The function, or the file for a cycle.
    pub name: String,
    pub why: Vec<String>,
    pub related: Vec<Place>,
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

/// Work orders of each kind, most costly first.
#[derive(Debug, Default)]
pub struct Orders {
    pub tangled: Vec<Order>,
    pub copied: Vec<Order>,
    pub circular: Vec<Order>,
    pub unused: Vec<Order>,
}

impl Orders {
    pub fn new(
        scan: &Scan,
        found: &Assessment,
        history: &History,
        coverage: Option<&Coverage>,
        settings: &Settings,
    ) -> Self {
        let context = Context {
            history,
            coverage,
            limits: settings.limits,
        };
        let copies = Copies::new(scan);
        let tests = tests_by_subject(scan);
        let is_unused = |path: &str, line: usize| {
            let mut unused = found.unused.iter();
            unused.any(|s| s.path == path && s.function.line == line)
        };
        let mut orders = Self {
            tangled: rank(scan, history, &settings.limits)
                .iter()
                .filter(|f| !is_unused(&f.path, f.function.line))
                .map(|f| context.tangled(f, &copies))
                .collect(),
            copied: found.copied.iter().map(|g| context.copied(g)).collect(),
            circular: found.circular.iter().map(|c| context.circular(c)).collect(),
            unused: found.unused.iter().map(|s| context.unused(s)).collect(),
        };
        for list in [&mut orders.copied, &mut orders.circular, &mut orders.unused] {
            list.sort_by(|a, b| (b.cost, &a.path, a.line).cmp(&(a.cost, &b.path, b.line)));
            for order in list {
                order.test = test_for(&tests, &order.path);
            }
        }
        orders
    }

    pub fn of(&self, kind: Kind) -> &[Order] {
        match kind {
            Kind::Tangled => &self.tangled,
            Kind::Copied => &self.copied,
            Kind::Circular => &self.circular,
            Kind::Unused => &self.unused,
        }
    }

    /// The best of each kind takes turns, because nothing we can measure says
    /// how a cycle compares with a copy.
    pub fn in_turns(&self) -> Vec<&Order> {
        let longest = Kind::ALL.iter().map(|k| self.of(*k).len()).max();
        (0..longest.unwrap_or(0))
            .flat_map(|i| Kind::ALL.iter().filter_map(move |k| self.of(*k).get(i)))
            .collect()
    }
}

struct Context<'a> {
    history: &'a History,
    coverage: Option<&'a Coverage>,
    limits: Limits,
}

impl Context<'_> {
    fn tests_first(&self, name: &str, test: Option<&str>, coverage: Option<u8>) -> String {
        match (coverage, test) {
            (Some(share), _) if share >= TESTED => {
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

    fn tangled(&self, finding: &crate::Finding, copies: &Copies) -> Order {
        let f = &finding.function;
        let limits = &self.limits;
        let coverage = self.coverage.and_then(|c| c.of(&finding.path, f));
        let over: Vec<String> = [
            (
                "complexity",
                u64::from(f.tangle()),
                u64::from(limits.complexity),
            ),
            ("lines of code", f.own_lines as u64, limits.lines as u64),
            ("nesting", u64::from(f.nesting), u64::from(limits.nesting)),
        ]
        .into_iter()
        .filter(|(_, value, limit)| value > limit)
        .map(|(what, value, limit)| format!("{what} {value} (limit {limit})"))
        .collect();
        let related: Vec<Place> = copies
            .of(&finding.path, f.line)
            .into_iter()
            .map(|c| Place {
                what: format!("{} ({}% alike)", c.name, c.similarity),
                path: c.path,
                line: c.line,
            })
            .collect();

        let mut plan = vec![self.tests_first(&f.name, finding.test.as_deref(), coverage)];
        if f.nesting > limits.nesting {
            plan.push("Flatten the nesting, for example with early returns".into());
        }
        if f.tangle() > limits.complexity || f.own_lines > limits.lines {
            plan.push("Extract steps that make sense on their own, not arbitrary pieces".into());
        }
        if !related.is_empty() {
            plan.push("Share the logic with its near copies, if they mean the same thing".into());
        }
        plan.push("Keep behavior the same and add no features".into());

        let effort = Effort::of(f.own_lines);
        // Fixing a huge function in one go is how things break.
        let goal = |value: u64, limit: u64| match effort {
            Effort::S | Effort::M => limit,
            _ => limit.max(value / 2),
        };
        Order {
            kind: Kind::Tangled,
            path: finding.path.clone(),
            line: f.line,
            name: f.name.clone(),
            why: vec![
                over.join(", "),
                self.changed(finding.changes, finding.fixes),
            ],
            related,
            effort,
            test: finding.test.clone(),
            coverage,
            plan,
            done: vec![
                "All tests pass".into(),
                format!(
                    "{} has complexity of at most {}, at most {} lines of code and nesting of at most {}",
                    f.name,
                    goal(f.tangle().into(), limits.complexity.into()),
                    goal(f.own_lines as u64, limits.lines as u64),
                    goal(f.nesting.into(), limits.nesting.into()),
                ),
                NO_NEW_DEBT.into(),
            ],
            debt: finding.debt,
            cost: finding.cost,
        }
    }

    fn changed(&self, changes: usize, fixes: usize) -> String {
        format!(
            "changed in {changes} of the last {} commits, {fixes} of them fixes",
            self.history.commits
        )
    }

    fn copied(&self, group: &Group) -> Order {
        let first = &group.spots[0];
        let mut touches: Vec<Touch> = group
            .spots
            .iter()
            .flat_map(|s| self.history.function(s.path, &s.function.name))
            .copied()
            .collect();
        touches.sort_by_key(|t| t.age);
        let changes = touches.len();
        touches.dedup_by_key(|t| t.age);
        let together = changes - touches.len();
        let mut why = vec![
            format!(
                "{} near copies, {} lines more than one version needs",
                group.spots.len(),
                group.extra_lines()
            ),
            self.changed(touches.len(), touches.iter().filter(|t| t.fix).count()),
        ];
        if together > 0 {
            why.push(format!(
                "{together} times, copies had to be changed together"
            ));
        }
        let debt = length_debt(group.extra_lines(), &self.limits);
        let coverage = self.coverage.and_then(|c| c.of(first.path, first.function));
        Order {
            kind: Kind::Copied,
            path: first.path.to_string(),
            line: first.function.line,
            name: first.function.name.clone(),
            why,
            related: group.spots[1..]
                .iter()
                .map(|s| Place {
                    path: s.path.to_string(),
                    line: s.function.line,
                    what: s.function.name.clone(),
                })
                .collect(),
            effort: Effort::of(group.spots.iter().map(|s| s.function.own_lines).sum()),
            test: None,
            coverage,
            plan: vec![
                "Compare the copies. If they only look alike by chance, leave them and say so"
                    .into(),
                "Make sure tests cover what each copy does differently".into(),
                "Move the shared part to one place, and pass in what differs".into(),
                "Keep behavior the same and add no features".into(),
            ],
            done: vec![
                "All tests pass".into(),
                "The shared logic exists once".into(),
                NO_NEW_DEBT.into(),
            ],
            debt,
            cost: cost(debt, &touches, &[]),
        }
    }

    fn circular(&self, cycle: &Cycle) -> Order {
        let cut = &cycle.steps[cycle.weakest];
        let next = &cycle.steps[(cycle.weakest + 1) % cycle.steps.len()];
        let takes = if cut.names.is_empty() {
            "the whole module".to_string()
        } else {
            cut.names.join(", ")
        };
        let mut touches: Vec<Touch> = cycle
            .steps
            .iter()
            .flat_map(|s| self.history.file(&s.path))
            .copied()
            .collect();
        touches.sort_by_key(|t| t.age);
        touches.dedup_by_key(|t| t.age);
        let mut why = vec![format!(
            "{} files import each other in a circle",
            cycle.steps.len()
        )];
        if cycle.files.len() > cycle.steps.len() {
            why.push(format!(
                "part of a knot of {} files that all need each other",
                cycle.files.len()
            ));
        }
        Order {
            kind: Kind::Circular,
            path: cut.path.clone(),
            line: cut.line,
            name: format!("import of {}", next.path),
            why,
            related: cycle
                .steps
                .iter()
                .enumerate()
                .map(|(i, step)| Place {
                    path: step.path.clone(),
                    line: step.line,
                    what: format!("imports {}", cycle.steps[(i + 1) % cycle.steps.len()].path),
                })
                .collect(),
            effort: Effort::of(20 * cycle.steps.len()),
            test: None,
            coverage: None,
            plan: vec![
                format!("Start with {}, which takes the least: {takes}", cut.path),
                format!(
                    "Move what it needs out of {} into a file that imports neither",
                    next.path
                ),
                "Do not hide the import inside a function".into(),
                "Keep public imports working and add no features".into(),
            ],
            done: vec![
                "All tests pass".into(),
                format!("{} no longer imports {}", cut.path, next.path),
                NO_NEW_DEBT.into(),
            ],
            debt: 500 * cycle.files.len() as u64,
            // Small knots come undone. Big ones need many steps.
            cost: cost(0, &[], &touches) / cycle.files.len() as u64,
        }
    }

    fn unused(&self, spot: &crate::Spot) -> Order {
        let f = spot.function;
        let debt = length_debt(f.own_lines, &self.limits);
        Order {
            kind: Kind::Unused,
            path: spot.path.to_string(),
            line: f.line,
            name: f.name.clone(),
            why: vec![
                "nothing in this repo mentions its name".into(),
                format!("{} lines of code to read past", f.own_lines),
            ],
            related: Vec::new(),
            effort: Effort::S,
            test: None,
            coverage: None,
            plan: vec![
                "Check that nothing calls it in a way a search would miss".into(),
                format!("Delete {}", f.name),
                "Delete anything that only it used".into(),
            ],
            done: vec![
                "The project builds and all tests pass".into(),
                format!("{} is gone", f.name),
                NO_NEW_DEBT.into(),
            ],
            debt,
            cost: debt,
        }
    }
}

const NO_NEW_DEBT: &str = "`codling check` shows no new debt";
