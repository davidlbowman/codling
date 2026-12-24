use crate::{open, print_json, stdout};
use anyhow::{Context, Result};
use codling_core::{
    Assessment, Coverage, Debts, History, Kind, Order, Orders, SCHEMA_VERSION, Settings, power,
    scan_with,
};
use serde::Serialize;
use std::io::Write;
use std::path::Path;

/// How many commits of history count as recent. Chosen with `codling-eval`.
const WINDOW: usize = 2000;

#[derive(Serialize)]
pub struct Output {
    schema_version: u32,
    commits_considered: usize,
    pub shallow_history: bool,
    pub power: u64,
    pub debt: Debts,
    pub work_orders: Vec<Order>,
}

pub fn find(
    path: &Path,
    kind: Option<Kind>,
    count: usize,
    coverage: Option<&Path>,
) -> Result<Output> {
    let root = open(path)?;
    let settings = Settings::read(&root)?;
    let (history, scan) = rayon::join(
        || History::read(&root, "HEAD", WINDOW),
        || scan_with(&root, &settings),
    );
    let history = history.context("work orders need a git repo with at least one commit")?;
    let scan = scan?;
    let coverage = match coverage {
        Some(report) => Some(
            Coverage::read(report, &scan)
                .with_context(|| format!("cannot use {}", report.display()))?,
        ),
        None => None,
    };
    let found = Assessment::new(&scan, &settings.limits);
    let orders = Orders::new(&scan, &found, &history, coverage.as_ref(), &settings);
    let debt = found.debts();
    let work_orders = match kind {
        Some(kind) => orders.of(kind).iter().take(count).cloned().collect(),
        None => orders.in_turns().into_iter().take(count).cloned().collect(),
    };
    Ok(Output {
        schema_version: SCHEMA_VERSION,
        commits_considered: history.commits,
        shallow_history: history.shallow,
        power: power(&debt, found.lines),
        debt,
        work_orders,
    })
}

pub fn run(output: &Output, json: bool) -> Result<()> {
    if json {
        return print_json(output);
    }
    let mut out = stdout();
    write(&mut out, output)?;
    out.flush()?;
    Ok(())
}

pub fn write(out: &mut impl Write, output: &Output) -> Result<()> {
    if output.shallow_history {
        writeln!(
            out,
            "Warning: this is a shallow clone, so the ranking may be wrong.\n"
        )?;
    }
    if output.work_orders.is_empty() {
        writeln!(out, "Nothing to fix here. Your codling is thriving.")?;
    }
    for order in &output.work_orders {
        writeln!(out, "Target  {}:{}  {}", order.path, order.line, order.name)?;
        rows(out, "Why", &order.why)?;
        writeln!(
            out,
            "Kind    {}, effort {:?}",
            order.kind.name(),
            order.effort
        )?;
        let related: Vec<String> = order
            .related
            .iter()
            .take(6)
            .map(|p| format!("{}:{}  {}", p.path, p.line, p.what))
            .collect();
        rows(out, "Related", &related)?;
        if order.related.len() > related.len() {
            let more = order.related.len() - related.len();
            writeln!(out, "        and {more} more")?;
        }
        match (&order.test, order.coverage) {
            (_, Some(share)) => writeln!(out, "Tests   cover {share}% of it")?,
            (Some(test), None) => writeln!(out, "Tests   maybe {test}")?,
            (None, None) if order.kind == Kind::Tangled => {
                writeln!(out, "Risk    no test file with a matching name")?;
            }
            (None, None) => {}
        }
        for (label, steps) in [("Plan", &order.plan), ("Done", &order.done)] {
            let steps: Vec<String> = steps
                .iter()
                .enumerate()
                .map(|(i, step)| format!("{}. {step}", i + 1))
                .collect();
            rows(out, label, &steps)?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn rows(out: &mut impl Write, label: &str, rows: &[String]) -> Result<()> {
    for (i, row) in rows.iter().enumerate() {
        writeln!(out, "{:<7} {row}", if i == 0 { label } else { "" })?;
    }
    Ok(())
}
