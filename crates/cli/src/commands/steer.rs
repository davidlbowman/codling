//! Sends an agent to give the codebase one way to do something, with nobody
//! there to answer questions.

use super::fix::Times;
use super::fix::agent::Agent;
use super::fix::judge::{Changes, Loss, Tests};
use super::fix::show::{advise, look_and_undo};
use super::skill::SKILL;
use crate::args::SteerArgs;
use crate::commands::check::{check, write_text};
use crate::output::print;
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Settings, snapshot};
use codling_telemetry::{Facts, in_span};
use std::process::ExitCode;
use std::time::Instant;

/// Files that agents always read.
const INSTRUCTIONS: [&str; 3] = ["CLAUDE.md", "AGENTS.md", "GEMINI.md"];

pub fn run(repo: &Repo, args: &SteerArgs) -> Result<ExitCode> {
    let started = Instant::now();
    let test = repo.settings.test.as_deref();
    let mut tests = Tests::new(test);
    if !args.plan && !args.dry_run && !tests.pass(repo)? {
        println!("The tests already fail, so changes could not be checked.");
        return Ok(ExitCode::FAILURE);
    }
    let start = snapshot(&repo.root)?;
    let prompt = write_prompt(args, test, &start);
    if args.dry_run {
        print!("{prompt}");
        return Ok(ExitCode::SUCCESS);
    }

    let agent = Agent::new(args.agent.as_deref(), test)?.allow(&args.allow);
    println!("Sending in {}. It uses your own account.", agent.name());
    let agent_started = Instant::now();
    let report = in_span("agent", || agent.work(&repo.root, &prompt));
    let agent_time = agent_started.elapsed();
    let end = snapshot(&repo.root)?;
    let changes = Changes { start, end };
    let (loss, usage) = match report {
        Ok(report) => {
            println!("{}\n", report.answer.trim_end());
            (judge(repo, args, &changes, &mut tests)?, report.usage)
        }
        Err(problem) => {
            println!("{problem:#}\n");
            (Some(Loss::Unfinished), None)
        }
    };
    if let Some(loss) = &loss {
        println!("This does not count. {}", loss.reason());
    }
    let times = Times {
        total: started.elapsed(),
        agent: agent_time,
        tests: tests.time,
    };
    println!("{}", times.describe(usage.as_ref()));
    let paths = changes.paths(repo)?;
    if !paths.is_empty() {
        advise(&look_and_undo(&changes, loss.is_none()));
    }

    let mut facts = Facts::new();
    facts.add("codling.repo", repo.name());
    facts.add("codling.mode", if args.plan { "plan" } else { "change" });
    facts.add("codling.agent", agent.name().to_string());
    facts.add("codling.files_changed", paths.len() as f64);
    facts.add("codling.outcome", loss.as_ref().map_or("won", Loss::name));
    times.add_to(&mut facts, usage.as_ref());
    facts.send("codling.steer");
    Ok(match loss {
        None => ExitCode::SUCCESS,
        Some(_) => ExitCode::FAILURE,
    })
}

/// Why the work does not count, if it does not.
fn judge(
    repo: &Repo,
    args: &SteerArgs,
    changes: &Changes,
    tests: &mut Tests,
) -> Result<Option<Loss>> {
    let paths = changes.paths(repo)?;
    if args.plan {
        return Ok((!paths.is_empty()).then_some(Loss::NotAsked));
    }
    if paths.is_empty() {
        return Ok(Some(Loss::NothingDone));
    }
    // It may add rules, but not change what is measured.
    let settings = Settings::read(&repo.root)?;
    let measures = |s: &Settings| (s.limits, s.ignore.clone(), s.test.clone());
    if measures(&settings) != measures(&repo.settings) {
        return Ok(Some(Loss::Dodged("codling.toml".into())));
    }
    let is_ignore_file = |p: &&String| p.ends_with(".gitignore") || p.ends_with(".ignore");
    if let Some(path) = paths.iter().find(is_ignore_file) {
        return Ok(Some(Loss::Dodged(path.clone())));
    }
    let repo = Repo::open(&repo.root)?;
    let report = in_span("measure", || check(&repo, Some(&changes.start)))?;
    print(|out| write_text(out, &report))?;
    println!();
    if !tests.pass(&repo)? {
        return Ok(Some(Loss::TestsFail));
    }
    if report.comparison.debt_after.total() > report.comparison.debt_before.total() {
        return Ok(Some(Loss::MoreDebt));
    }
    let is_written = paths
        .iter()
        .any(|p| INSTRUCTIONS.iter().any(|name| p.ends_with(name)));
    Ok((!is_written).then_some(Loss::NotWritten))
}

/// The skill, and how to follow it when nobody can answer.
fn write_prompt(args: &SteerArgs, test: Option<&str>, start: &str) -> String {
    let skill = SKILL.splitn(3, "---\n").last().unwrap_or(SKILL).trim();
    let job = match &args.job {
        Some(job) => format!("Only look at this job: {job}."),
        None => "Look at every job that applies.".into(),
    };
    let mut prompt = format!(
        "Steer this codebase by following the guide below. Nobody can answer questions, so \
         where it says to ask, decide yourself.\n\n{job}\n\n"
    );
    if args.plan {
        prompt += "Do steps 1 and 2 only. Change no files. End with the table, and one line \
                   that says which choice you would make first and why.\n";
    } else {
        prompt += &format!(
            "Then make one choice, and only one: the first in that order that you can finish now. \
             Do steps 3 and 4 for it until no old code is left.\n\n\
             - Change only what the choice needs. Add no features, and change no behavior except \
             a bug that the choice is there to stop. Name each one you stopped.\n\
             - The choice has to be in the file agents always read, and a check has to fail when \
             someone goes against it. Prove that once by breaking the rule, then undo that.\n\
             - Leave the limits, `ignore` and `test` in codling.toml, and ignore files, as they \
             are.\n\
             - Run `codling check --base {start}` when you are done. Debt should not be worse.\n\
             - Do not commit, stash or undo anything that was there before you.\n\
             - End with at most eight short lines: what you chose and why, how many places you \
             moved, what checks it now, and what you would choose next.\n"
        );
        if let Some(test) = test {
            prompt += &format!("- Run the tests with `{test}`. They pass now.\n");
        }
    }
    prompt + "\n---\n\n" + skill + "\n"
}
