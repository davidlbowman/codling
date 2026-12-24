//! Decides whether a fix is a win, from measurements and tests.

use crate::commands::check::{CheckReport, check, write_text};
use crate::commands::home::best_hit;
use crate::output::print;
use crate::repo::Repo;
use anyhow::{Context, Result};
use codling_core::{SETTINGS_FILE, git};
use codling_telemetry::in_span;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How much of a failed test run to show.
const TEST_LINES_SHOWN: usize = 30;

/// Snapshots from before and after the agent worked.
pub struct Changes {
    pub start: String,
    pub end: String,
}

impl Changes {
    pub fn paths(&self, repo: &Repo) -> Result<Vec<String>> {
        let range = ["diff", "--name-only", &self.start, &self.end];
        let paths = git(&repo.root, &range)?;
        Ok(paths.lines().map(str::to_string).collect())
    }
}

pub enum Outcome {
    Won(CheckReport),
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
    NothingDone,
    /// It was only asked for a plan.
    NotAsked,
    MoreDebt,
    /// The next agent would not know about the choice.
    NotWritten,
}

impl Outcome {
    /// A short name, to count them by.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Won(_) => "won",
            Self::Unchanged => "unchanged",
            Self::Lost(loss) => loss.name(),
        }
    }
}

impl Loss {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Unfinished => "unfinished",
            Self::Dodged(_) => "dodged",
            Self::TestsFail => "tests fail",
            Self::DebtRemains => "debt remains",
            Self::NothingDone => "unchanged",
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
            Self::NothingDone => "The agent changed nothing.".into(),
            Self::NotAsked => "It changed files, but was only asked for a plan.".into(),
            Self::MoreDebt => "There is more debt now.".into(),
            Self::NotWritten => {
                "The choice is not in CLAUDE.md or AGENTS.md, so the next agent will not know it."
                    .into()
            }
        }
    }
}

/// Runs the team's tests, and keeps track of how long they take.
pub struct Tests<'a> {
    command: Option<&'a str>,
    pub time: Duration,
}

impl<'a> Tests<'a> {
    pub fn new(command: Option<&'a str>) -> Self {
        Self {
            command,
            time: Duration::ZERO,
        }
    }

    pub fn exist(&self) -> bool {
        self.command.is_some()
    }

    /// Do they pass? Also yes if there are none.
    pub fn pass(&mut self, repo: &Repo) -> Result<bool> {
        let Some(command) = self.command else {
            return Ok(true);
        };
        println!("Running `{command}`.");
        let started = Instant::now();
        let failure = in_span("tests", || run_tests(repo, command))?;
        self.time += started.elapsed();
        if let Some(output) = &failure {
            println!("{output}\n");
        }
        Ok(failure.is_none())
    }
}

/// Believes the measurements and the tests, not what the agent says.
pub fn judge(repo: &Repo, changes: &Changes, tests: &mut Tests) -> Result<Outcome> {
    let paths = changes.paths(repo)?;
    if paths.is_empty() {
        return Ok(Outcome::Unchanged);
    }
    if let Some(path) = paths.into_iter().find(|p| is_ignore_file(p)) {
        return Ok(Outcome::Lost(Loss::Dodged(path)));
    }
    let report = in_span("measure", || check(repo, Some(&changes.start)))?;
    print(|out| write_text(out, &report))?;
    println!();
    if !tests.pass(repo)? {
        return Ok(Outcome::Lost(Loss::TestsFail));
    }
    Ok(match best_hit(&report.comparison) {
        Some(_) => Outcome::Won(report),
        None => Outcome::Lost(Loss::DebtRemains),
    })
}

fn is_ignore_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    [".gitignore", ".ignore", SETTINGS_FILE].contains(&name)
}

/// The end of the output, if they fail.
fn run_tests(repo: &Repo, test: &str) -> Result<Option<String>> {
    let (shell, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let output = Command::new(shell)
        .args([flag, test])
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("cannot run `{test}`"))?;
    if output.status.success() {
        return Ok(None);
    }
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.lines().collect();
    let last = &lines[lines.len().saturating_sub(TEST_LINES_SHOWN)..];
    Ok(Some(last.join("\n")))
}
