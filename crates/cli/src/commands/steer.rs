//! Sends an agent to give the codebase one way to do something, with nobody
//! there to answer questions.

use crate::agent::{Agent, Attempt, Goal, Outcome, SKILL, Task, Tests};
use crate::args::SteerArgs;
use crate::output::print;
use crate::repo::Repo;
use crate::reports::standards::measure;
use crate::screen::advise;
use anyhow::Result;
use codling_core::{Standards, snapshot};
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

    let agent = Agent::new(args.agent.as_deref(), test)?;
    let agent = agent.allow(&["codling standard".into()]).allow(&args.allow);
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
    let mut advice = Vec::new();
    if matches!(attempt.outcome, Outcome::Planned) {
        let report = measure(repo, &Standards::read(&repo.root)?)?;
        print(|out| report.write(out, 0))?;
        advice.extend(report.how_to_decide());
    }
    println!("{}", attempt.describe_time(started.elapsed(), &tests));
    if !attempt.changes.paths(repo)?.is_empty() {
        advice.extend(attempt.changes.look_and_undo(is_good));
        advise(&advice);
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
        prompt += "Do steps 1 and 2 only. Write one file in standards/ for each of the three jobs \
                   that matter most, or fewer, and leave out `use`, because a person decides. \
                   Run `codling standard` to see that each one works and its counts are right. \
                   Change no other files. End with one line for each job: which way you would \
                   choose, and why. Codling shows the counts itself.\n";
    } else {
        prompt += &format!(
            "Then make one choice, and only one: the first in that order that you can finish now. \
             Do steps 3 and 4 for it until no old code is left. If a standard there already has old places left, finish that \
             one instead.\n\n\
             - Change only what the choice needs. Add no features, and change no behavior except \
             a bug that the choice is there to stop. Name each one you stopped.\n\
             - The choice has to be in a file in standards/, and its old places have to go down. \
             Run `codling standard sync` so that agents know. If another tool checks it, prove \
             that once by breaking the rule, then undo that.\n\
             - Leave codling.toml, ignore files and the standards there already as they are, \
             unless you finish one of those.\n\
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
