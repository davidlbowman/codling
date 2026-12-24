use crate::{open, print_json, stdout, tenths};
use anyhow::{Context, Result};
use codling_core::{
    Assessment, Change, Commits, Comparison, SCHEMA_VERSION, Settings, base, compare, scan_with,
};
use serde::Serialize;
use std::io::Write;
use std::path::Path;

#[derive(Serialize)]
pub struct Output {
    schema_version: u32,
    base: String,
    #[serde(flatten)]
    pub comparison: Comparison,
}

/// Compares the files on disk with a commit.
pub fn find(path: &Path, against: Option<&str>) -> Result<Output> {
    let root = open(path)?;
    let settings = Settings::read(&root)?;
    let base = match against {
        Some(base) => base.to_string(),
        None => base(&root, &settings).context("cannot find the commit to compare with")?,
    };
    let (before, after) = rayon::join(
        || Commits::default().scan(&root, &base, &settings),
        || scan_with(&root, &settings),
    );
    let (before, after) = (before?, after?);
    let comparison = compare(
        &Assessment::new(&before, &settings.limits),
        &Assessment::new(&after, &settings.limits),
    );
    Ok(Output {
        schema_version: SCHEMA_VERSION,
        base,
        comparison,
    })
}

/// Returns whether anything got worse.
pub fn run(output: &Output, json: bool, markdown: bool) -> Result<bool> {
    let is_worse = !output.comparison.worse.is_empty();
    if json {
        print_json(output)?;
        return Ok(is_worse);
    }
    let mut out = stdout();
    if markdown {
        write_markdown(&mut out, &output.comparison)?;
    } else {
        write(&mut out, output)?;
    }
    out.flush()?;
    Ok(is_worse)
}

fn verdict(c: &Comparison) -> &'static str {
    let less_debt = c.debt_before.total().cmp(&c.debt_after.total());
    match c.power_after.cmp(&c.power_before).then(less_debt) {
        std::cmp::Ordering::Greater => "stronger",
        std::cmp::Ordering::Less => "weaker",
        std::cmp::Ordering::Equal => "no change",
    }
}

pub fn limits(debt: u64) -> String {
    format!("{}.{:02}", debt / 1000, debt % 1000 / 10)
}

fn describe(change: &Change) -> String {
    let name = if change.name.is_empty() {
        String::new()
    } else {
        format!("  {}", change.name)
    };
    format!(
        "{:<8} {}{name}  {} -> {}",
        change.kind.name(),
        change.path,
        limits(change.before),
        limits(change.after)
    )
}

pub fn write(out: &mut impl Write, output: &Output) -> Result<()> {
    let c = &output.comparison;
    writeln!(
        out,
        "Power {} -> {}  {}  (compared with {})",
        tenths(c.power_before),
        tenths(c.power_after),
        verdict(c),
        output.base.get(..10).unwrap_or(&output.base),
    )?;
    writeln!(
        out,
        "Debt  {} -> {}",
        limits(c.debt_before.total()),
        limits(c.debt_after.total())
    )?;
    for (title, changes) in [("Worse", &c.worse), ("Better", &c.better)] {
        if changes.is_empty() {
            continue;
        }
        writeln!(out, "\n{title}, in limits over")?;
        for change in changes.iter().take(20) {
            writeln!(out, "  {}", describe(change))?;
        }
        if changes.len() > 20 {
            writeln!(out, "  and {} more", changes.len() - 20)?;
        }
    }
    Ok(())
}

fn write_markdown(out: &mut impl Write, c: &Comparison) -> Result<()> {
    writeln!(
        out,
        "### Codling: {}\n\nPower {} → {}, debt {} → {}",
        verdict(c),
        tenths(c.power_before),
        tenths(c.power_after),
        limits(c.debt_before.total()),
        limits(c.debt_after.total())
    )?;
    for (title, changes) in [("Worse", &c.worse), ("Better", &c.better)] {
        if changes.is_empty() {
            continue;
        }
        writeln!(out, "\n**{title}**\n\n```text")?;
        for change in changes.iter().take(20) {
            writeln!(out, "{}", describe(change))?;
        }
        writeln!(out, "```")?;
        if changes.len() > 20 {
            writeln!(out, "\nand {} more", changes.len() - 20)?;
        }
    }
    Ok(())
}
