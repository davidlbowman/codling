use std::fmt;
use std::io::{self, Read};
use std::os::unix::process::ExitStatusExt;
use std::process::{self, Child, ExitStatus, Output};

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Failed(i32),
    Killed(i32),
}

impl From<ExitStatus> for Outcome {
    fn from(status: ExitStatus) -> Self {
        match (status.code(), status.signal()) {
            (Some(0), _) => Outcome::Done,
            (Some(code), _) => Outcome::Failed(code),
            (None, signal) => Outcome::Killed(signal.unwrap_or_default()),
        }
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Done => write!(f, "job of {} done", process::id()),
            Outcome::Failed(code) => write!(f, "Command::new failed with {code}"),
            Outcome::Killed(signal) => write!(f, "killed by signal {signal}"),
        }
    }
}

pub fn finish(mut job: Child) -> io::Result<(Outcome, String)> {
    let mut text = String::new();
    if let Some(stdout) = job.stdout.as_mut() {
        stdout.read_to_string(&mut text)?;
    }
    Ok((job.wait()?.into(), text))
}

pub fn first_line(output: &Output) -> Option<&str> {
    std::str::from_utf8(&output.stdout).ok()?.lines().next()
}
