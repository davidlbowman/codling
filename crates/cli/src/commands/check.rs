use crate::args::CheckArgs;
use crate::output::{Out, print, print_json, write_first};
use crate::repo::Repo;
use anyhow::{Context, Result};
use codling_core::{
    Assessment, Change, CommitScanner, Comparison, RuleChange, SCHEMA_VERSION, Standard,
    branch_start, compare, compare_rules, format_debt, format_power,
};
use codling_telemetry::{in_span, join};
use serde::Serialize;
use std::cmp::Ordering;
use std::process::ExitCode;

const CHANGES_SHOWN: usize = 20;
const SHORT_HASH: usize = 10;

#[derive(Serialize)]
pub struct CheckReport {
    schema_version: u32,
    base: String,
    #[serde(flatten)]
    pub comparison: Comparison,
    /// Rules of the team's standard that are broken more or less often.
    pub standard: Vec<RuleChange>,
}

impl CheckReport {
    fn got_worse(&self) -> bool {
        let breaks_more = |rule: &RuleChange| rule.after > rule.before;
        !self.comparison.worse.is_empty() || self.standard.iter().any(breaks_more)
    }
}

/// Shows what changed. Fails if anything got worse, but only if asked to.
pub fn run(repo: &Repo, args: &CheckArgs) -> Result<ExitCode> {
    let report = check(repo, args.base.as_deref())?;
    if args.json {
        print_json(&report)?;
    } else if args.markdown {
        print(|out| write_markdown(out, &report))?;
    } else {
        print(|out| write_text(out, &report))?;
    }
    let fails = args.strict && report.got_worse();
    Ok(if fails {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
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
    let standard = Standard::read(root, settings)?;
    let (broken_before, broken_after) = join(
        || {
            in_span("standard in commit", || {
                standard.check_commit(root, &base, settings)
            })
        },
        || in_span("standard on disk", || standard.check_disk(root, settings)),
    );
    let comparison = compare(
        &Assessment::new(&before, &settings.limits),
        &Assessment::new(&after, &settings.limits),
    );
    Ok(CheckReport {
        schema_version: SCHEMA_VERSION,
        base,
        comparison,
        standard: compare_rules(&broken_before?, &broken_after?),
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

fn describe_rule(change: &RuleChange) -> String {
    format!(
        "{}  broken in {} -> {} places",
        change.rule, change.before, change.after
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
    if !report.standard.is_empty() {
        writeln!(out, "\nYour standard")?;
        write_first(
            out,
            CHANGES_SHOWN,
            report.standard.iter().map(describe_rule),
        )?;
    }
    Ok(())
}

fn write_markdown(out: Out, report: &CheckReport) -> Result<()> {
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
    if !report.standard.is_empty() {
        writeln!(out, "\n**Your standard**\n\n```text")?;
        write_first(
            out,
            CHANGES_SHOWN,
            report.standard.iter().map(describe_rule),
        )?;
        writeln!(out, "```")?;
    }
    Ok(())
}
