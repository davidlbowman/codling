//! Sends an agent to give the codebase one way to do something, with nobody
//! there to answer questions.

use crate::agent::{Agent, Attempt, Goal, Outcome, SKILL, Task, Tests};
use crate::args::SteerArgs;
use crate::repo::Repo;
use crate::screen::advise;
use anyhow::Result;
use codling_core::snapshot;
use std::process::ExitCode;
use std::time::Instant;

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
    let task = Task {
        goal: if args.plan { Goal::Plan } else { Goal::OneWay },
        prompt: &prompt,
        start,
    };
    let attempt = Attempt::make(repo, &agent, &mut tests, task)?;
    let is_good = match &attempt.outcome {
        Outcome::Won(_) | Outcome::Planned => true,
        Outcome::Unchanged => {
            println!("This does not count. The agent changed nothing.");
            false
        }
        Outcome::Lost(loss) => {
            println!("This does not count. {}", loss.reason());
            false
        }
    };
    println!("{}", attempt.describe_time(started.elapsed(), &tests));
    if !attempt.changes.paths(repo)?.is_empty() {
        advise(&attempt.changes.look_and_undo(is_good));
    }

    let mut facts = attempt.facts(repo, started.elapsed(), &tests)?;
    facts.add("codling.mode", if args.plan { "plan" } else { "change" });
    facts.send("codling.steer");
    Ok(attempt.outcome.exit_code())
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
