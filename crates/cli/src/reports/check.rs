//! What changed in the debt and the standard since another commit.

use crate::agent::is_outdated;
use crate::output::{Out, write_first};
use crate::repo::Repo;
use anyhow::{Context, Result};
use codling_core::{
    Assessment, Change, CommitScanner, Comparison, SCHEMA_VERSION, StandardChange, Standards,
    branch_start, compare, format_debt, format_power,
};
use codling_telemetry::{in_span, join};
use serde::Serialize;
use std::cmp::Ordering;

const CHANGES_SHOWN: usize = 20;
const SHORT_HASH: usize = 10;
const OUTDATED: &str =
    "Your agents do not know your standards as they are now. Run `codling standard sync`.";

#[derive(Serialize)]
pub struct CheckReport {
    schema_version: u32,
    base: String,
    #[serde(flatten)]
    pub comparison: Comparison,
    /// Standards with more or fewer old places than before.
    pub standards: Vec<StandardChange>,
    /// The files that agents read say something else than the standards do.
    pub instructions_outdated: bool,
}

impl CheckReport {
    pub fn got_worse(&self) -> bool {
        let slipped = |change: &StandardChange| change.after > change.before;
        !self.comparison.worse.is_empty()
            || self.standards.iter().any(slipped)
            || self.instructions_outdated
    }
}

/// Compares the files on disk with a commit, or else with where the branch
/// started.
pub fn check(repo: &Repo, base: Option<&str>) -> Result<CheckReport> {
    let (root, settings) = (&repo.root, &repo.settings);
    let base = match base {
        Some(base) => base.to_string(),
        None => branch_start(root, settings).context("cannot find the commit to compare with")?,
    };
    let (before, after) = join(
        || {
            in_span("scan commit", || {
                CommitScanner::default().scan(root, &base, settings)
            })
        },
        || repo.scan(),
    );
    let (before, after) = (before?, after?);
    let standards = Standards::read(root)?;
    let (places_before, places_after) = join(
        || {
            in_span("standards in commit", || {
                standards.places_in_commit(root, &base, settings)
            })
        },
        || in_span("standards on disk", || standards.places(root, settings)),
    );
    let comparison = compare(
        &Assessment::new(&before, &settings.limits),
        &Assessment::new(&after, &settings.limits),
    );
    Ok(CheckReport {
        schema_version: SCHEMA_VERSION,
        base,
        comparison,
        standards: standards.compare(&places_before?, &places_after?),
        instructions_outdated: is_outdated(root, &standards),
    })
}

fn verdict(c: &Comparison) -> &'static str {
    let less_debt = c.debt_before.total().cmp(&c.debt_after.total());
    match c.power_after.cmp(&c.power_before).then(less_debt) {
        Ordering::Greater => "stronger",
        Ordering::Less => "weaker",
        Ordering::Equal => "no change",
    }
}

fn describe(change: &Change) -> String {
    let place = [change.path.as_str(), &change.name];
    let place: Vec<&str> = place.into_iter().filter(|p| !p.is_empty()).collect();
    format!(
        "{:<8} {}  {} -> {}",
        change.kind.name(),
        place.join("  "),
        format_debt(change.before),
        format_debt(change.after)
    )
}

/// Titles and changes, without the empty ones.
fn sections(c: &Comparison) -> impl Iterator<Item = (&'static str, &[Change])> {
    [("Worse", c.worse.as_slice()), ("Better", &c.better)]
        .into_iter()
        .filter(|(_, changes)| !changes.is_empty())
}

fn describe_standard(change: &StandardChange) -> String {
    format!(
        "{}  {} -> {} old places",
        change.standard, change.before, change.after
    )
}

pub fn write_text(out: Out, report: &CheckReport) -> Result<()> {
    let c = &report.comparison;
    writeln!(
        out,
        "Power {} -> {}  {}  (compared with {})",
        format_power(c.power_before),
        format_power(c.power_after),
        verdict(c),
        report.base.get(..SHORT_HASH).unwrap_or(&report.base),
    )?;
    writeln!(
        out,
        "Debt  {} -> {}",
        format_debt(c.debt_before.total()),
        format_debt(c.debt_after.total())
    )?;
    for (title, changes) in sections(c) {
        writeln!(out, "\n{title}, in limits over")?;
        write_first(out, CHANGES_SHOWN, changes.iter().map(describe))?;
    }
    if !report.standards.is_empty() {
        writeln!(out, "\nYour standards")?;
        write_first(
            out,
            CHANGES_SHOWN,
            report.standards.iter().map(describe_standard),
        )?;
    }
    if report.instructions_outdated {
        writeln!(out, "\n{OUTDATED}")?;
    }
    Ok(())
}

pub fn write_markdown(out: Out, report: &CheckReport) -> Result<()> {
    let c = &report.comparison;
    writeln!(
        out,
        "### Codling: {}\n\nPower {} → {}, debt {} → {}",
        verdict(c),
        format_power(c.power_before),
        format_power(c.power_after),
        format_debt(c.debt_before.total()),
        format_debt(c.debt_after.total())
    )?;
    for (title, changes) in sections(c) {
        writeln!(out, "\n**{title}**\n\n```text")?;
        write_first(out, CHANGES_SHOWN, changes.iter().map(describe))?;
        writeln!(out, "```")?;
    }
    if !report.standards.is_empty() {
        writeln!(out, "\n**Your standards**\n\n```text")?;
        write_first(
            out,
            CHANGES_SHOWN,
            report.standards.iter().map(describe_standard),
        )?;
        writeln!(out, "```")?;
    }
    if report.instructions_outdated {
        writeln!(out, "\n{OUTDATED}")?;
    }
    Ok(())
}
