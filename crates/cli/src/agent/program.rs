use super::stream::Report;
use crate::output::redraw_line;
use crate::trace::claude_environment;
use anyhow::{Context, Result, ensure};
use std::env;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, IsTerminal, Read, Write, stdout};
use std::path::Path;
use std::process::{ChildStdout, Command, Stdio};
use std::sync::Mutex;
use std::thread::{scope, sleep};
use std::time::{Duration, Instant};

const DEFAULT: &str = "claude";
const FRAME_TIME: Duration = Duration::from_millis(200);

/// A coding agent that reads its task from standard input. It is never taken
/// from the repo's settings, so cloning a repo cannot choose what runs.
pub(crate) struct Agent {
    program: String,
    arguments: Vec<String>,
    /// Does it say what it is doing, in the way Claude Code does?
    reports: bool,
}

impl Agent {
    pub(crate) fn new(command: Option<&str>, test: Option<&str>) -> Result<Self> {
        let command = command.unwrap_or(DEFAULT);
        let mut words = command.split_whitespace().map(str::to_string);
        let program = words.next().context("the agent needs a command")?;
        let mut arguments: Vec<String> = words.collect();
        let reports = command == DEFAULT;
        if reports {
            arguments.extend(["-p", "--output-format", "stream-json", "--verbose"].map(Into::into));
            // It may edit files, but only run these. Your own settings still
            // apply, and anything else that would need approval is refused.
            arguments
                .extend(["--permission-mode", "acceptEdits", "--allowedTools"].map(Into::into));
            arguments.push("Bash(codling check:*)".into());
            arguments.extend(test.map(|t| format!("Bash({t}:*)")));
        }
        Ok(Self {
            program,
            arguments,
            reports,
        })
    }

    /// Lets it run more commands without asking.
    pub(crate) fn allow(mut self, commands: &[String]) -> Self {
        if self.reports {
            let tools = commands.iter().map(|c| format!("Bash({c}:*)"));
            self.arguments.extend(tools);
        }
        self
    }

    pub(crate) fn name(&self) -> &str {
        &self.program
    }

    /// Shows what it is doing until it is done.
    pub(crate) fn work(&self, root: &Path, prompt: &str) -> Result<Report> {
        let mut command = Command::new(&self.program);
        if self.reports {
            command.envs(claude_environment());
        }
        let mut child = command
            .args(&self.arguments)
            .current_dir(root)
            .env("PATH", path_with_codling()?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .with_context(|| {
                format!(
                    "cannot start `{}`. Install it, or choose another with --agent",
                    self.program
                )
            })?;
        let mut stdin = child.stdin.take().expect("stdin is piped");
        let output = child.stdout.take().expect("stdout is piped");
        let doing = Mutex::new(String::from("getting ready"));
        let report = scope(|threads| {
            // An agent that stops early closes its input, which shows up below.
            threads.spawn(move || stdin.write_all(prompt.as_bytes()));
            let reading = threads.spawn(|| self.listen(output, &doing));
            let started = Instant::now();
            while !reading.is_finished() {
                show_progress(started.elapsed(), &doing.lock().unwrap());
                sleep(FRAME_TIME);
            }
            reading.join().expect("reading does not panic")
        })?;
        if stdout().is_terminal() {
            redraw_line("");
        }
        ensure!(
            child.wait()?.success(),
            "{} stopped with an error.\n{}",
            self.program,
            report.answer
        );
        Ok(report)
    }

    fn listen(&self, output: ChildStdout, doing: &Mutex<String>) -> Result<Report> {
        let mut report = Report::default();
        let mut output = BufReader::new(output);
        if !self.reports {
            let mut answer = Vec::new();
            output.read_to_end(&mut answer)?;
            report.answer = String::from_utf8_lossy(&answer).into_owned();
            return Ok(report);
        }
        for line in output.lines() {
            if let Some(now) = report.read(&line?) {
                *doing.lock().unwrap() = now;
            }
        }
        Ok(report)
    }
}

fn show_progress(elapsed: Duration, doing: &str) {
    if !stdout().is_terminal() {
        return;
    }
    let moves = ["⚔    ", " ⚔   ", "  ⚔  ", "   ⚔ "];
    let shown = moves[(elapsed.as_millis() / FRAME_TIME.as_millis()) as usize % moves.len()];
    redraw_line(&format!("  {shown} {}  {doing}", clock(elapsed)));
}

/// Such as `2:05`.
pub(super) fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Lets the agent run this same `codling`, even if it is not installed.
fn path_with_codling() -> Result<OsString> {
    let program = env::current_exe()?;
    let own = program.parent().map(Path::to_path_buf);
    let path = env::var_os("PATH").unwrap_or_default();
    let directories = own.into_iter().chain(env::split_paths(&path));
    Ok(env::join_paths(directories)?)
}
