use anyhow::{Context, Result};
use codling_core::{Finding, History, Limits, rank, scan};
use serde::Serialize;
use std::io::{BufWriter, Write};
use std::path::Path;

/// How many commits of history count as recent. Chosen with `codling-eval`.
const WINDOW: usize = 2000;

#[derive(Serialize)]
struct Output<'a> {
    schema_version: u32,
    limits: Limits,
    commits_considered: usize,
    shallow_history: bool,
    files_with_debt: usize,
    work_orders: Vec<WorkOrder<'a>>,
}

#[derive(Serialize)]
struct WorkOrder<'a> {
    #[serde(flatten)]
    finding: &'a Finding,
    plan: Vec<String>,
    done: Vec<String>,
}

pub fn run(root: &Path, json: bool, count: usize) -> Result<()> {
    let history = History::read(root, "HEAD", WINDOW)
        .context("`codling next` needs a git repo with at least one commit")?;
    let limits = Limits::default();
    let findings = rank(&scan(root), &history.changes(), &limits);
    let output = Output {
        schema_version: codling_core::SCHEMA_VERSION,
        limits,
        commits_considered: history.commits.len(),
        shallow_history: history.shallow,
        files_with_debt: findings.len(),
        work_orders: findings
            .iter()
            .take(count)
            .map(|f| work_order(f, &limits))
            .collect(),
    };

    let mut out = BufWriter::new(std::io::stdout().lock());
    if json {
        serde_json::to_writer_pretty(&mut out, &output).map_err(std::io::Error::from)?;
        writeln!(out)?;
    } else {
        print(&mut out, &output)?;
    }
    out.flush()?;
    Ok(())
}

fn work_order<'a>(finding: &'a Finding, limits: &Limits) -> WorkOrder<'a> {
    let worst = &finding.functions[0];
    let mut plan = vec![match &finding.test {
        Some(test) => format!(
            "Check whether {test} covers {}, and add what is missing",
            worst.name
        ),
        None => format!("Add tests that pin what {} does today", worst.name),
    }];
    if worst.nesting > limits.nesting {
        plan.push("Flatten the nesting, for example with early returns".into());
    }
    if worst.complexity > limits.complexity || worst.lines > limits.lines {
        plan.push("Extract steps that make sense on their own, not arbitrary pieces".into());
    }
    plan.push("Keep behavior the same and add no features".into());
    WorkOrder {
        finding,
        plan,
        done: vec![
            "All tests pass".into(),
            format!(
                "{} has complexity of at most {}, at most {} lines and nesting of at most {}",
                worst.name, limits.complexity, limits.lines, limits.nesting
            ),
            "No other function goes over those limits".into(),
        ],
    }
}

fn print(out: &mut impl Write, output: &Output) -> Result<()> {
    if output.shallow_history {
        writeln!(
            out,
            "Warning: this is a shallow clone, so the ranking may be wrong.\n"
        )?;
    }
    if output.files_with_debt == 0 {
        writeln!(out, "Nothing is over its limits. Your codling is thriving.")?;
    }
    let limits = &output.limits;
    for order in &output.work_orders {
        let f = order.finding;
        let worst = &f.functions[0];
        writeln!(out, "Target  {}:{}  {}", f.path, worst.line, worst.name)?;
        let over: Vec<String> = [
            (
                "complexity",
                worst.complexity as usize,
                limits.complexity as usize,
            ),
            ("lines", worst.lines, limits.lines),
            ("nesting", worst.nesting as usize, limits.nesting as usize),
        ]
        .into_iter()
        .filter(|(_, value, limit)| value > limit)
        .map(|(what, value, limit)| format!("{what} {value} (limit {limit})"))
        .collect();
        writeln!(out, "Why     {}", over.join(", "))?;
        writeln!(
            out,
            "        file changed in {} of the last {} commits",
            f.changes, output.commits_considered
        )?;
        if f.functions.len() > 1 {
            let others: Vec<_> = f.functions[1..].iter().take(3).map(|f| &*f.name).collect();
            writeln!(
                out,
                "Also    {} more over the limits here: {}",
                f.functions.len() - 1,
                others.join(", ")
            )?;
        }
        match &f.test {
            Some(test) => writeln!(out, "Tests   maybe {test}")?,
            None => writeln!(out, "Risk    no test file with a matching name")?,
        }
        for (label, steps) in [("Plan", &order.plan), ("Done", &order.done)] {
            for (i, step) in steps.iter().enumerate() {
                let label = if i == 0 { label } else { "" };
                writeln!(out, "{label:<7} {}. {step}", i + 1)?;
            }
        }
        writeln!(out)?;
    }
    Ok(())
}
