use crate::output::say;
use crate::repo::Repo;
use crate::trace::in_span;
use anyhow::{Context, Result};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How much of a failed test run to show.
const LINES_SHOWN: usize = 30;

/// Runs the team's tests, and keeps track of how long they take.
pub(crate) struct Tests<'a> {
    command: Option<&'a str>,
    pub time: Duration,
}

impl<'a> Tests<'a> {
    pub(crate) fn new(command: Option<&'a str>) -> Self {
        Self {
            command,
            time: Duration::ZERO,
        }
    }

    pub(crate) fn exist(&self) -> bool {
        self.command.is_some()
    }

    /// Do they pass? Also yes if there are none.
    pub(crate) fn pass(&mut self, repo: &Repo) -> Result<bool> {
        let Some(command) = self.command else {
            return Ok(true);
        };
        say!("Running `{command}`.");
        let started = Instant::now();
        let failure = in_span("tests", || run_command(repo, command))?;
        self.time += started.elapsed();
        if let Some(output) = &failure {
            say!("{output}\n");
        }
        Ok(failure.is_none())
    }
}

/// The end of the output, if the command fails.
pub(super) fn run_command(repo: &Repo, command: &str) -> Result<Option<String>> {
    let (shell, flag) = if cfg!(windows) {
        ("cmd", "/C")
    } else {
        ("sh", "-c")
    };
    let output = Command::new(shell)
        .args([flag, command])
        .current_dir(&repo.root)
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("cannot run `{command}`"))?;
    if output.status.success() {
        return Ok(None);
    }
    let text = [output.stdout, output.stderr].concat();
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.lines().collect();
    let last = &lines[lines.len().saturating_sub(LINES_SHOWN)..];
    Ok(Some(last.join("\n")))
}
