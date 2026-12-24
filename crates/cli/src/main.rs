mod agent;
mod args;
mod commands;
mod creature;
mod output;
mod repo;
mod reports;
mod screen;
mod trace;

use anyhow::Result;
use args::{Cli, Command};
use clap::{CommandFactory, FromArgMatches};
use commands::{
    badge, check, debt, fix, home, hook, init, mcp, next, onboard, react, scan, skill, standard,
    steer, team, watch,
};
use repo::Repo;
use std::io::{self, ErrorKind};
use std::process::ExitCode;

fn main() -> Result<ExitCode> {
    let matches = Cli::command().get_matches();
    let name = matches.subcommand_name().unwrap_or("home");
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    match trace::record(name, || run(cli)) {
        // `codling scan | head` closes the pipe early, which is fine.
        Err(error) if is_closed_pipe(&error) => Ok(ExitCode::SUCCESS),
        result => result,
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let repo = Repo::open(&cli.path)?;
    match cli.command {
        None => home::run(&repo)?,
        Some(Command::Init { name, back }) => init::run(repo, name, back)?,
        Some(Command::Onboard { dry_run }) => onboard::run(&repo, dry_run)?,
        Some(Command::Watch) => watch::run(&repo)?,
        Some(Command::Team { top }) => team::run(&repo, top)?,
        Some(Command::Badge) => badge::run(&repo)?,
        Some(Command::Scan { json, top }) => scan::run(&repo, json, top)?,
        Some(Command::Debt { json, top }) => debt::run(&repo, json, top)?,
        Some(Command::Next(args)) => next::run(&repo, &args)?,
        Some(Command::Standard(args)) => standard::run(&repo, &args)?,
        Some(Command::Skill) => skill::run(&repo)?,
        Some(Command::React) => react::run(&repo)?,
        Some(Command::Hook) => hook::run(&repo)?,
        Some(Command::Fix(args)) => return fix::run(&repo, &args),
        Some(Command::Steer(args)) => return steer::run(&repo, &args),
        Some(Command::Check(args)) => return check::run(&repo, &args),
        Some(Command::Mcp) => mcp::run(&repo)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn is_closed_pipe(error: &anyhow::Error) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == ErrorKind::BrokenPipe)
}
