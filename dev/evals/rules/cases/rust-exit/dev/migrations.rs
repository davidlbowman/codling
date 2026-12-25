use std::process::{self, Command, ExitStatus};

pub enum Outcome {
    Applied(u32),
    Failed { step: u32, code: i32 },
}

pub fn outcome(step: u32, status: ExitStatus) -> Outcome {
    match status.code() {
        Some(0) => Outcome::Applied(step),
        code => Outcome::Failed { step, code: code.unwrap_or(-1) },
    }
}

pub fn finish(outcomes: &[Outcome]) -> usize {
    outcomes
        .iter()
        .find_map(|outcome| match outcome {
            Outcome::Failed { code, .. } => Some(*code),
            Outcome::Applied(_) => None,
        })
        .map_or(outcomes.len(), |code| process::exit(code)) //~
}

pub fn lock_name() -> String {
    format!("migrate-{}.lock", process::id())
}

pub fn command(step: u32) -> Command {
    let mut command = Command::new("psql");
    command.arg("--set=ON_ERROR_STOP=1").arg(format!("--file={step:04}.sql"));
    command
}
