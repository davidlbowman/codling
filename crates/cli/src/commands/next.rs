use crate::args::{NextArgs, NextQuery};
use crate::output::{Out, print, print_json};
use crate::repo::Repo;
use anyhow::{Context, Result};
use codling_core::{
    Assessment, Coverage, DebtKind, Debts, History, SCHEMA_VERSION, WorkOrder, WorkOrders,
};
use codling_telemetry::{in_span, join};
use serde::Serialize;

/// How many commits of history count as recent. Chosen with `codling-eval`.
const HISTORY_WINDOW: usize = 2000;
const RELATED_SHOWN: usize = 6;

#[derive(Serialize)]
pub struct NextReport {
    schema_version: u32,
    commits_considered: usize,
    #[serde(rename = "shallow_history")]
    is_shallow: bool,
    pub power: u64,
    pub debt: Debts,
    pub work_orders: Vec<WorkOrder>,
}

/// Shows the debt worth fixing next.
pub fn run(repo: &Repo, args: &NextArgs) -> Result<()> {
    let report = find_work(repo, &args.query)?;
    if args.json {
        print_json(&report)
    } else {
        print(|out| write_report(out, &report))
    }
}

pub fn find_work(repo: &Repo, query: &NextQuery) -> Result<NextReport> {
    let (history, scan) = join(
        || {
            in_span("read history", || {
                History::read(&repo.root, "HEAD", HISTORY_WINDOW)
            })
        },
        || repo.scan(),
    );
    let history = history.context("work orders need a git repo with at least one commit")?;
    let scan = scan?;
    let coverage = query
        .coverage
        .as_ref()
        .map(|report| {
            Coverage::read(report, &scan)
                .with_context(|| format!("cannot use {}", report.display()))
        })
        .transpose()?;
    let assessment = in_span("assess", || Assessment::new(&scan, &repo.settings.limits));
    let orders = in_span("rank", || {
        WorkOrders::new(
            &scan,
            &assessment,
            &history,
            coverage.as_ref(),
            &repo.settings,
        )
    });
    let wanted = match query.kind {
        Some(kind) => orders.of(kind).iter().collect(),
        None => orders.in_turns(),
    };
    let health = assessment.health();
    Ok(NextReport {
        schema_version: SCHEMA_VERSION,
        commits_considered: history.commits,
        is_shallow: history.is_shallow,
        power: health.power(),
        debt: health.debt,
        work_orders: wanted.into_iter().take(query.count).cloned().collect(),
    })
}

fn write_report(out: Out, report: &NextReport) -> Result<()> {
    if report.is_shallow {
        writeln!(
            out,
            "Warning: this is a shallow clone, so the ranking may be wrong.\n"
        )?;
    }
    if report.work_orders.is_empty() {
        writeln!(out, "Nothing to fix here. Your codling is thriving.")?;
    }
    for order in &report.work_orders {
        write_order(out, order)?;
        writeln!(out)?;
    }
    Ok(())
}

pub fn write_order(out: Out, order: &WorkOrder) -> Result<()> {
    let target = format!("{}:{}  {}", order.path, order.line, order.name);
    write_rows(out, "Target", &[target])?;
    write_rows(out, "Why", &order.why)?;
    let kind = format!("{}, effort {:?}", order.kind.name(), order.effort);
    write_rows(out, "Kind", &[kind])?;
    write_rows(out, "Related", &related(order))?;
    write_tests(out, order)?;
    write_rows(out, "Plan", &numbered(&order.plan))?;
    write_rows(out, "Done", &numbered(&order.done))
}

fn related(order: &WorkOrder) -> Vec<String> {
    let mut rows: Vec<String> = order
        .related
        .iter()
        .take(RELATED_SHOWN)
        .map(|r| format!("{}:{}  {}", r.path, r.line, r.what))
        .collect();
    if order.related.len() > RELATED_SHOWN {
        rows.push(format!("and {} more", order.related.len() - RELATED_SHOWN));
    }
    rows
}

fn write_tests(out: Out, order: &WorkOrder) -> Result<()> {
    let (label, row) = match (&order.test, order.coverage) {
        (_, Some(share)) => ("Tests", format!("cover {share}% of it")),
        (Some(test), None) => ("Tests", format!("maybe {test}")),
        (None, None) if order.kind == DebtKind::Tangled => {
            ("Risk", "no test file with a matching name".into())
        }
        (None, None) => return Ok(()),
    };
    write_rows(out, label, &[row])
}

fn numbered(steps: &[String]) -> Vec<String> {
    let steps = steps.iter().zip(1..);
    steps.map(|(step, i)| format!("{i}. {step}")).collect()
}

/// Only the first row gets the label.
fn write_rows(out: Out, label: &str, rows: &[String]) -> Result<()> {
    for (i, row) in rows.iter().enumerate() {
        writeln!(out, "{:<7} {row}", if i == 0 { label } else { "" })?;
    }
    Ok(())
}
