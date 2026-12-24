use crate::output::{Out, print, print_json};
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Assessment, DebtKind, Debts, Health, SCHEMA_VERSION, Spot, format_power};
use serde::Serialize;
use std::cmp::Reverse;

#[derive(Serialize)]
struct DebtReport {
    schema_version: u32,
    power: u64,
    lines: usize,
    debt: Debts,
    items: Vec<DebtItem>,
}

#[derive(Serialize)]
struct DebtItem {
    kind: DebtKind,
    path: String,
    name: String,
    debt: u64,
}

/// Shows all debt by kind.
pub(crate) fn run(repo: &Repo, json: bool, top: usize) -> Result<()> {
    let scan = repo.scan()?;
    let assessment = Assessment::new(&scan, &repo.settings.limits);
    let health = assessment.health();
    if json {
        return print_json(&DebtReport {
            schema_version: SCHEMA_VERSION,
            power: health.power(),
            lines: health.lines,
            debt: health.debt,
            items: items(&assessment),
        });
    }
    print(|out| {
        writeln!(
            out,
            "Power {} of 100, from {} lines of code",
            format_power(health.power()),
            health.lines
        )?;
        for kind in DebtKind::ALL {
            Section::new(kind, &assessment, top).write(out, &health)?;
        }
        Ok(())
    })
}

/// Largest first.
fn items(assessment: &Assessment) -> Vec<DebtItem> {
    let mut items: Vec<DebtItem> = assessment
        .debt_by_key()
        .into_iter()
        .map(|(key, debt)| DebtItem {
            kind: key.kind,
            path: key.path,
            name: key.name,
            debt,
        })
        .collect();
    items.sort_by_key(|i| Reverse(i.debt));
    items
}

/// The worst debt of one kind.
struct Section {
    title: &'static str,
    kind: DebtKind,
    count: usize,
    unit: &'static str,
    lines: Vec<String>,
}

impl Section {
    fn new(kind: DebtKind, found: &Assessment, top: usize) -> Self {
        let (title, count, unit, lines) = match kind {
            DebtKind::Tangled => {
                let lines = tangled_lines(found, top);
                ("Tangled", found.tangled.len(), "functions", lines)
            }
            DebtKind::Copied => {
                let lines = copied_lines(found, top);
                ("Copied", found.copied.len(), "groups", lines)
            }
            DebtKind::Circular => {
                let lines = circular_lines(found, top);
                ("Circular", found.circular.len(), "knots", lines)
            }
            DebtKind::Unused => {
                let lines = found.unused.iter().take(top).map(place).collect();
                ("Unused", found.unused.len(), "functions", lines)
            }
        };
        Self {
            title,
            kind,
            count,
            unit,
            lines,
        }
    }

    fn write(&self, out: Out, health: &Health) -> Result<()> {
        let share = 100 * health.debt.of(self.kind) / health.debt.total().max(1);
        writeln!(
            out,
            "\n{:<9} {} {}, {share}% of all debt",
            self.title, self.count, self.unit
        )?;
        for line in &self.lines {
            writeln!(out, "  {line}")?;
        }
        Ok(())
    }
}

fn place(spot: &Spot) -> String {
    format!(
        "{}:{}  {}",
        spot.path, spot.function.line, spot.function.name
    )
}

fn tangled_lines(found: &Assessment, top: usize) -> Vec<String> {
    let mut worst: Vec<&Spot> = found.tangled.iter().collect();
    worst.sort_by_key(|s| Reverse(found.limits.tangled_debt(s.function)));
    let line = |s: &&Spot| {
        let (tangle, lines) = (s.function.tangle(), s.function.own_lines);
        format!("{}  complexity {tangle}, {lines} lines", place(s))
    };
    worst.iter().take(top).map(line).collect()
}

fn copied_lines(found: &Assessment, top: usize) -> Vec<String> {
    let groups = found.copied.iter().take(top);
    groups
        .map(|group| {
            format!(
                "{} copies, {} extra lines  {}",
                group.spots().count(),
                group.extra_lines(),
                place(&group.first)
            )
        })
        .collect()
}

fn circular_lines(found: &Assessment, top: usize) -> Vec<String> {
    let cycles = found.circular.iter().take(top);
    cycles
        .map(|cycle| {
            let paths: Vec<&str> = cycle.steps.iter().map(|s| s.path.as_str()).collect();
            let start = paths.first().unwrap_or(&"");
            let files = cycle.files.len();
            format!("{files} files, such as {} -> {start}", paths.join(" -> "))
        })
        .collect()
}
