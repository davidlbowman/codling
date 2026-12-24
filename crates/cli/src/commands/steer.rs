//! Sends an agent to give the codebase one way to do something, with nobody
//! there to answer questions.

use crate::agent::{Agent, Attempt, Codemod, Goal, Outcome, SKILL, Task, Tests, is_outdated};
use crate::args::SteerArgs;
use crate::output::{places, print, say};
use crate::repo::Repo;
use crate::reports::standards::measure;
use crate::screen::advise;
use anyhow::Result;
use codling_core::{Standards, snapshot};
use std::fmt::Write;
use std::process::ExitCode;
use std::time::Instant;

pub(crate) fn run(repo: &Repo, args: &SteerArgs) -> Result<ExitCode> {
    let started = Instant::now();
    let test = repo.settings.test.as_deref();
    let mut tests = Tests::new(test);
    if !args.plan && !args.dry_run && !tests.pass(repo)? {
        say!("The tests already fail, so changes could not be checked.");
        return Ok(ExitCode::FAILURE);
    }
    let start = snapshot(&repo.root)?;
    let is_free_to_choose = !args.plan && !args.dry_run && args.job.is_none();
    // An agent only gets what cannot be done without one.
    let moved = if is_free_to_choose {
        move_without_agent(repo, &mut tests)?
    } else {
        Moved::Nothing
    };
    if matches!(moved, Moved::Finished) {
        return Ok(ExitCode::SUCCESS);
    }
    let prompt = moved.describe() + &write_prompt(args, test, &start);
    if args.dry_run {
        print(|out| Ok(write!(out, "{prompt}")?))?;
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
    report(
        repo,
        &attempt,
        &attempt.describe_time(started.elapsed(), &tests),
    )?;

    let mut facts = attempt.facts(repo, started.elapsed(), &tests)?;
    facts.add("codling.mode", if args.plan { "plan" } else { "change" });
    facts.send("codling.steer");
    Ok(attempt.outcome.exit_code())
}

fn report(repo: &Repo, attempt: &Attempt, time: &str) -> Result<()> {
    let is_good = matches!(attempt.outcome, Outcome::Won(_) | Outcome::Planned);
    match &attempt.outcome {
        Outcome::Unchanged => say!("This does not count. The agent changed nothing."),
        Outcome::Lost(loss) => say!("This does not count. {}", loss.reason()),
        Outcome::Won(_) | Outcome::Planned => {}
    }
    let mut advice = Vec::new();
    if matches!(attempt.outcome, Outcome::Planned) {
        let report = measure(repo, &Standards::read(&repo.root)?)?;
        print(|out| report.write(out, 0))?;
        advice.extend(report.how_to_decide());
    }
    say!("{time}");
    if !attempt.changes.paths(repo)?.is_empty() {
        advice.extend(attempt.changes.look_and_undo(is_good));
        advise(&advice);
    }
    Ok(())
}

enum Moved {
    Nothing,
    /// The name of a standard that still has old code.
    Partly(String),
    Finished,
}

impl Moved {
    fn describe(&self) -> String {
        match self {
            Self::Partly(name) => format!(
                "Codling already moved what it could of the standard {name}. Finish that one. \
                 What is left needs judgement, and what moved needs a review.\n\n"
            ),
            Self::Nothing | Self::Finished => String::new(),
        }
    }
}

fn move_without_agent(repo: &Repo, tests: &mut Tests) -> Result<Moved> {
    let standards = Standards::read(&repo.root)?;
    let report = measure(repo, &standards)?;
    let Some(name) = report.movable() else {
        return Ok(Moved::Nothing);
    };
    let codemod = Codemod::plan(repo, &standards, name)?;
    if codemod.moved() == 0 {
        return Ok(Moved::Nothing);
    }
    let moved = places(codemod.moved());
    if !codemod.write_if_tests_pass(repo, tests)? {
        say!("Moving {moved} of {name} broke the tests, so Codling put them back.");
        return Ok(Moved::Nothing);
    }
    say!("Moved {moved} of {name} without an agent.");
    let left = measure(repo, &standards)?.places_left(name);
    if left > 0 || is_outdated(&repo.root, &standards) {
        return Ok(Moved::Partly(name.to_string()));
    }
    say!("No old code is left. Look at it with git diff.");
    Ok(Moved::Finished)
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
        prompt += "Do steps 1 and 2 only. Write one file in codling/ for each of the three jobs \
                   that matter most, or fewer, with `options` and not `use` or `ban`, because a \
                   person decides. \
                   Run `codling standard` to see that each one works and its counts are right. \
                   Change no other files. End with one line for each job: which way you would \
                   choose, and why. Codling shows the counts itself.\n";
    } else {
        write!(
            prompt,
            "Then make one choice, and only one: the first in that order that you can finish now. \
             Do steps 3 and 4 for it until no old code is left. If a standard there already has old places left, finish that \
             one instead.\n\n\
             - Change only what the choice needs. Add no features, and change no behavior except \
             a bug that the choice is there to stop. Name each one you stopped.\n\
             - The choice has to be in a file in codling/, and its old places have to go down. \
             Run `codling standard sync` so that agents know. Prove once that it is held, by \
             breaking the rule and running `codling check --strict`, then undo that.\n\
             - Do not edit places by hand that a `swap` or `rewrite` can move. Write one, and \
             run `codling standard move`. Edit by hand only what differs from place to place.\n\
             - Leave codling.toml, ignore files and the standards there already as they are, \
             unless you finish one of those. Then only add a `swap` or `rewrite`.\n\
             - Run `codling check --base {start}` when you are done. Debt should not be worse.\n\
             - Do not commit, stash or undo anything that was there before you.\n\
             - End with at most eight short lines: what you chose and why, how many places you \
             moved, what checks it now, and what you would choose next.\n"
        ).expect("a string takes any text");
        if let Some(test) = test {
            writeln!(prompt, "- Run the tests with `{test}`. They pass now.")
                .expect("a string takes any text");
        }
    }
    prompt + "\n---\n\n" + skill + "\n"
}
