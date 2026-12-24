//! Decides whether an agent's work counts. It believes measurements and tests,
//! not what the agent says.

use super::{Changes, Tests};
use crate::output::print;
use crate::repo::Repo;
use crate::reports::check::{CheckReport, check, write_text};
use anyhow::Result;
use codling_core::{
    SETTINGS_FILE, STANDARDS_DIRECTORY, Settings, Standard, Standards, standard_path,
};
use codling_telemetry::in_span;
use std::path::Path;
use std::process::ExitCode;

/// What the agent was sent to do.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Get rid of some debt.
    LessDebt,
    /// Settle on one way to do something, and write it down.
    OneWay,
    /// Write down the ways to do some jobs, and leave the choice to a person.
    Plan,
}

pub enum Outcome {
    Won(CheckReport),
    /// It wrote down what there is to choose from.
    Planned,
    Unchanged,
    Lost(Loss),
}

/// Why a fix does not count.
pub enum Loss {
    Unfinished,
    /// Hiding a file would look like fixing it. This one was changed.
    Dodged(String),
    TestsFail,
    DebtRemains,
    /// A standard that cannot be read.
    Broken(String),
    /// It was only asked for a plan.
    NotAsked,
    MoreDebt,
    /// It went the way it was told not to go.
    OldCodeAdded,
    /// No standard has fewer old places.
    NothingMoved,
    /// The next agent would not know about the choice.
    NotWritten,
}

impl Outcome {
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Won(_) | Self::Planned => ExitCode::SUCCESS,
            Self::Unchanged | Self::Lost(_) => ExitCode::FAILURE,
        }
    }

    /// A short name, to count them by.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Won(_) | Self::Planned => "won",
            Self::Unchanged => "unchanged",
            Self::Lost(loss) => loss.name(),
        }
    }
}

impl Loss {
    fn name(&self) -> &'static str {
        match self {
            Self::Unfinished => "unfinished",
            Self::Dodged(_) => "dodged",
            Self::TestsFail => "tests fail",
            Self::DebtRemains => "debt remains",
            Self::Broken(_) => "broken standard",
            Self::NotAsked => "not asked",
            Self::MoreDebt => "more debt",
            Self::OldCodeAdded => "old code added",
            Self::NothingMoved => "nothing moved",
            Self::NotWritten => "not written",
        }
    }

    pub fn reason(&self) -> String {
        match self {
            Self::Unfinished => "The agent did not finish.".into(),
            Self::Dodged(path) => format!("It changed what Codling looks at, in {path}."),
            Self::TestsFail => "The tests fail now.".into(),
            Self::DebtRemains => "The debt is still there.".into(),
            Self::Broken(problem) => format!("It wrote a standard that does not work.\n{problem}"),
            Self::NotAsked => {
                "It was only asked for a plan, but decided something or changed other files.".into()
            }
            Self::MoreDebt => "There is more debt now.".into(),
            Self::OldCodeAdded => "There is more code that goes against a standard now.".into(),
            Self::NothingMoved => format!(
                "No file in {STANDARDS_DIRECTORY}/ says what was decided, or no old code moved."
            ),
            Self::NotWritten => {
                "Agents are not told about the choice yet. `codling standard sync` does that."
                    .into()
            }
        }
    }
}

/// `repo` has the settings from before the agent worked.
pub fn judge(repo: &Repo, goal: Goal, changes: &Changes, tests: &mut Tests) -> Result<Outcome> {
    let paths = changes.paths(repo)?;
    if paths.is_empty() {
        return Ok(Outcome::Unchanged);
    }
    if let Some(path) = dodge(repo, goal, &paths) {
        return Ok(Outcome::Lost(Loss::Dodged(path)));
    }
    let standards = match Standards::read(&repo.root) {
        Ok(standards) => standards,
        Err(problem) => return Ok(Outcome::Lost(Loss::Broken(problem.to_string()))),
    };
    if goal == Goal::Plan {
        let is_open = |path: &String| {
            let standard = standard_in(path).and_then(|name| standards.find(name));
            standard.is_some_and(|s| s.chosen.is_none())
        };
        return Ok(if paths.iter().all(is_open) {
            Outcome::Planned
        } else {
            Outcome::Lost(Loss::NotAsked)
        });
    }
    let report = in_span("measure", || check(repo, Some(&changes.start)))?;
    print(|out| write_text(out, &report))?;
    println!();
    if !tests.pass(repo)? {
        return Ok(Outcome::Lost(Loss::TestsFail));
    }
    let loss = match goal {
        Goal::OneWay => why_not_one_way(&standards, &paths, &report),
        _ => report
            .comparison
            .best_hit()
            .is_none()
            .then_some(Loss::DebtRemains),
    };
    Ok(loss.map_or(Outcome::Won(report), Outcome::Lost))
}

fn why_not_one_way(standards: &Standards, paths: &[String], report: &CheckReport) -> Option<Loss> {
    let c = &report.comparison;
    if c.debt_after.total() > c.debt_before.total() {
        return Some(Loss::MoreDebt);
    }
    if report.standards.iter().any(|s| s.after > s.before) {
        return Some(Loss::OldCodeAdded);
    }
    // Codling cannot count what only another tool checks.
    let is_changed = |s: &Standard| paths.iter().any(|p| standard_in(p) == Some(&s.name));
    let is_checked_elsewhere =
        |s: &Standard| s.chosen.is_some() && s.checked_by.is_some() && is_changed(s);
    let is_moved = report.standards.iter().any(|s| s.after < s.before);
    if !is_moved && !standards.all.iter().any(is_checked_elsewhere) {
        return Some(Loss::NothingMoved);
    }
    report.instructions_outdated.then_some(Loss::NotWritten)
}

/// The file it changed to make Codling measure something else, if it did.
fn dodge(repo: &Repo, goal: Goal, paths: &[String]) -> Option<String> {
    let is_ignore_file =
        |path: &str| matches!(path.rsplit('/').next(), Some(".gitignore" | ".ignore"));
    // Deciding on standards is the job of only one goal, and dropping one is never.
    let is_dodged_standard = |path: &str| {
        standard_in(path)
            .is_some_and(|name| goal == Goal::LessDebt || !standard_path(&repo.root, name).exists())
    };
    let is_dodge = |path: &&String| is_ignore_file(path) || is_dodged_standard(path);
    if let Some(path) = paths.iter().find(is_dodge) {
        return Some(path.clone());
    }
    let is_same = Settings::read(&repo.root).is_ok_and(|after| after == repo.settings);
    (!is_same).then(|| SETTINGS_FILE.into())
}

/// The standard that a path is the file of.
fn standard_in(path: &str) -> Option<&str> {
    let (directory, file) = path.rsplit_once('/')?;
    let is_standards = Path::new(directory).ends_with(STANDARDS_DIRECTORY);
    file.strip_suffix(".toml").filter(|_| is_standards)
}
