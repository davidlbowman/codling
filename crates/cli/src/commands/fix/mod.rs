//! Sends an agent to fix the worst debt, and checks what it did.

mod prompt;
mod show;

use crate::agent::{Agent, Attempt, Goal, Outcome, Task, Tests};
use crate::args::{FixArgs, NextQuery};
use crate::creature::draw_next_foe;
use crate::output::{print, say};
use crate::repo::Repo;
use crate::reports::next::find_work;
use crate::screen::{advise, show, use_color};
use crate::trace::Facts;
use anyhow::Result;
use codling_core::{Standards, WorkOrder, snapshot};
use show::{advice, show_outcome};
use std::process::ExitCode;
use std::time::Instant;

pub(crate) fn run(repo: &Repo, args: &FixArgs) -> Result<ExitCode> {
    let started = Instant::now();
    let query = NextQuery {
        kind: args.kind,
        coverage: None,
        count: 1,
    };
    let work = find_work(repo, &query)?;
    let Some(order) = work.work_orders.first() else {
        say!("Nothing to fix here. Your codling is thriving.");
        return Ok(ExitCode::SUCCESS);
    };
    let test = repo.settings.test.as_deref();
    let mut tests = Tests::new(test);
    if !args.dry_run {
        show(&draw_next_foe(order, use_color()))?;
        if !tests.pass(repo)? {
            say!("The tests already fail, so a fix could not be checked.");
            return Ok(ExitCode::FAILURE);
        }
    }
    // Uncommitted work, and files the tests made, are not the agent's doing.
    let start = snapshot(&repo.root)?;
    let standards = Standards::read(&repo.root)?;
    let prompt = prompt::write(order, &standards, test, &start)?;
    if args.dry_run {
        print(|out| Ok(write!(out, "{prompt}")?))?;
        return Ok(ExitCode::SUCCESS);
    }

    let agent = Agent::new(args.agent.as_deref(), test)?;
    let task = Task {
        goal: Goal::LessDebt,
        prompt: &prompt,
        start,
    };
    let attempt = Attempt::make(repo, &agent, &mut tests, task)?;
    show_outcome(repo, order, &attempt.outcome)?;
    say!("{}", attempt.describe_time(started.elapsed(), &tests));
    advise(&advice(repo, order, &attempt)?);

    let mut facts = attempt.facts(repo, started.elapsed(), &tests)?;
    add_order(&mut facts, order, &attempt.outcome);
    facts.send("codling.fix");
    Ok(attempt.outcome.exit_code())
}

fn add_order(facts: &mut Facts, order: &WorkOrder, outcome: &Outcome) {
    facts.add("codling.kind", order.kind.name());
    facts.add("codling.effort", format!("{:?}", order.effort));
    facts.add("codling.target", format!("{} {}", order.path, order.name));
    let beaten = match outcome {
        Outcome::Won(report) => {
            let c = &report.comparison;
            c.debt_before.total() - c.debt_after.total()
        }
        _ => 0,
    };
    // In limits over, as people see it.
    facts.add("codling.debt_beaten", beaten as f64 / 1000.0);
}
