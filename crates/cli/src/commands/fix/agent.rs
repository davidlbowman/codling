use anyhow::{Context, Result, ensure};
use std::env;
use std::ffi::OsString;
use std::io::{IsTerminal, Write, stdout};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread::{scope, sleep};
use std::time::{Duration, Instant};

const DEFAULT: &str = "claude";

/// A coding agent that reads its task from standard input. It is never taken
/// from the repo's settings, so cloning a repo cannot choose what runs.
pub struct Agent {
    program: String,
    arguments: Vec<String>,
}

impl Agent {
    pub fn new(command: Option<&str>, test: Option<&str>) -> Result<Self> {
        let command = command.unwrap_or(DEFAULT);
        let mut words = command.split_whitespace().map(str::to_string);
        let program = words.next().context("the agent needs a command")?;
        let mut arguments: Vec<String> = words.collect();
        if command == DEFAULT {
            // It may edit files, but only run these. Your own settings still
            // apply, and anything else that would need approval is refused.
            arguments.extend(["-p", "--permission-mode", "acceptEdits"].map(String::from));
            arguments.push("--allowedTools".into());
            arguments.push("Bash(codling check:*)".into());
            arguments.extend(test.map(|t| format!("Bash({t}:*)")));
        }
        Ok(Self { program, arguments })
    }

    pub fn name(&self) -> &str {
        &self.program
    }

    /// Waits until it is done, and returns what it says.
    pub fn work(&self, root: &Path, prompt: &str) -> Result<String> {
        let mut child = Command::new(&self.program)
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
        let output = scope(|threads| {
            // An agent that stops early closes its input, which shows up below.
            threads.spawn(move || stdin.write_all(prompt.as_bytes()));
            let waiting = threads.spawn(|| child.wait_with_output());
            let started = Instant::now();
            while !waiting.is_finished() {
                show_time(started.elapsed());
                sleep(Duration::from_millis(200));
            }
            waiting.join().expect("waiting does not panic")
        })?;
        if stdout().is_terminal() {
            print!("\r\x1b[K");
        }
        let answer = String::from_utf8_lossy(&output.stdout).into_owned();
        ensure!(
            output.status.success(),
            "{} stopped with an error. Changes it made are still in your files.\n{answer}",
            self.program
        );
        Ok(answer)
    }
}

fn show_time(elapsed: Duration) {
    if !stdout().is_terminal() {
        return;
    }
    let moves = ["⚔    ", " ⚔   ", "  ⚔  ", "   ⚔ "];
    let seconds = elapsed.as_secs();
    let shown = moves[elapsed.as_millis() as usize / 200 % moves.len()];
    print!(
        "\r  {shown} Fighting for {}:{:02}. This can take several minutes",
        seconds / 60,
        seconds % 60
    );
    let _ = stdout().flush();
}

/// Lets the agent run this same `codling`, even if it is not installed.
fn path_with_codling() -> Result<OsString> {
    let program = env::current_exe()?;
    let own = program.parent().map(Path::to_path_buf);
    let path = env::var_os("PATH").unwrap_or_default();
    let directories = own.into_iter().chain(env::split_paths(&path));
    Ok(env::join_paths(directories)?)
}
