//! Decides whether an agent's work counts. It believes measurements and tests,
//! not what the agent says.

use super::{Changes, Tests};
use crate::output::print;
use crate::repo::Repo;
use crate::reports::check::{CheckReport, check, write_text};
use anyhow::Result;
use codling_core::{SETTINGS_FILE, Settings};
use codling_telemetry::in_span;
use std::process::ExitCode;

/// Files that agents always read.
const INSTRUCTIONS: [&str; 3] = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"];

/// What the agent was sent to do.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Get rid of some debt.
    LessDebt,
    /// Settle on one way to do something, and write it down.
    OneWay,
    /// Recommend something, and change nothing.
    Plan,
}

pub enum Outcome {
    Won(CheckReport),
    /// It only recommended something, as asked.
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
    /// It was only asked for a plan.
    NotAsked,
    MoreDebt,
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
            Self::NotAsked => "not asked",
            Self::MoreDebt => "more debt",
            Self::NotWritten => "not written",
        }
    }

    pub fn reason(&self) -> String {
        match self {
            Self::Unfinished => "The agent did not finish.".into(),
            Self::Dodged(path) => format!("It changed what Codling looks at, in {path}."),
            Self::TestsFail => "The tests fail now.".into(),
            Self::DebtRemains => "The debt is still there.".into(),
            Self::NotAsked => "It changed files, but was only asked for a plan.".into(),
            Self::MoreDebt => "There is more debt now.".into(),
            Self::NotWritten => {
                "The choice is not in CLAUDE.md or AGENTS.md, so the next agent will not know it."
                    .into()
            }
        }
    }
}

/// `repo` has the settings from before the agent worked.
pub fn judge(repo: &Repo, goal: Goal, changes: &Changes, tests: &mut Tests) -> Result<Outcome> {
    let paths = changes.paths(repo)?;
    match (goal, paths.is_empty()) {
        (Goal::Plan, true) => return Ok(Outcome::Planned),
        (Goal::Plan, false) => return Ok(Outcome::Lost(Loss::NotAsked)),
        (_, true) => return Ok(Outcome::Unchanged),
        (_, false) => {}
    }
    if let Some(path) = dodge(repo, goal, &paths) {
        return Ok(Outcome::Lost(Loss::Dodged(path)));
    }
    // The agent may have added rules.
    let repo = Repo::open(&repo.root)?;
    let report = in_span("measure", || check(&repo, Some(&changes.start)))?;
    print(|out| write_text(out, &report))?;
    println!();
    if !tests.pass(&repo)? {
        return Ok(Outcome::Lost(Loss::TestsFail));
    }
    let loss = match goal {
        Goal::OneWay => {
            let c = &report.comparison;
            if c.debt_after.total() > c.debt_before.total() {
                Some(Loss::MoreDebt)
            } else {
                (!is_written_down(&paths)).then_some(Loss::NotWritten)
            }
        }
        _ => report
            .comparison
            .best_hit()
            .is_none()
            .then_some(Loss::DebtRemains),
    };
    Ok(loss.map_or(Outcome::Won(report), Outcome::Lost))
}

/// The file it changed to make Codling measure something else, if it did.
fn dodge(repo: &Repo, goal: Goal, paths: &[String]) -> Option<String> {
    let is_ignore_file =
        |path: &&String| matches!(path.rsplit('/').next(), Some(".gitignore" | ".ignore"));
    if let Some(path) = paths.iter().find(is_ignore_file) {
        return Some(path.clone());
    }
    let is_same = Settings::read(&repo.root).is_ok_and(|mut after| {
        if goal == Goal::OneWay {
            after.standard = repo.settings.standard.clone();
        }
        after == repo.settings
    });
    (!is_same).then(|| SETTINGS_FILE.into())
}

fn is_written_down(paths: &[String]) -> bool {
    let is_read = |path: &String| INSTRUCTIONS.iter().any(|name| path.ends_with(name));
    paths.iter().any(is_read)
}
