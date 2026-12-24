//! Sends an agent to fix the worst debt, and checks what it did.

mod agent;
mod judge;
mod prompt;
mod show;
mod stream;

use super::home::draw_next_foe;
use super::next::find_work;
use crate::args::{FixArgs, NextQuery};
use crate::repo::Repo;
use crate::screen::use_color;
use agent::{Agent, clock};
use anyhow::Result;
use codling_core::{Standard, WorkOrder, snapshot};
use codling_telemetry::{Facts, in_span};
use judge::{Changes, Loss, Outcome, Tests, judge};
use show::{advice, advise, show, show_outcome};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use stream::Usage;

/// Leaves the changes uncommitted, so a person decides what to keep.
pub fn run(repo: &Repo, args: &FixArgs) -> Result<ExitCode> {
    let started = Instant::now();
    let query = NextQuery {
        kind: args.kind,
        coverage: None,
        count: 1,
    };
    let work = find_work(repo, &query)?;
    let Some(order) = work.work_orders.first() else {
        println!("Nothing to fix here. Your codling is thriving.");
        return Ok(ExitCode::SUCCESS);
    };
    let test = repo.settings.test.as_deref();
    let mut tests = Tests::new(test);
    if !args.dry_run {
        show(&draw_next_foe(order, use_color()))?;
        if !tests.pass(repo)? {
            println!("The tests already fail, so a fix could not be checked.");
            return Ok(ExitCode::FAILURE);
        }
    }
    // Uncommitted work, and files the tests made, are not the agent's doing.
    let start = snapshot(&repo.root)?;
    let standard = Standard::read(&repo.root, &repo.settings)?;
    let prompt = prompt::write(order, &standard, test, &start)?;
    if args.dry_run {
        print!("{prompt}");
        return Ok(ExitCode::SUCCESS);
    }

    let agent = Agent::new(args.agent.as_deref(), test)?;
    println!("Sending in {}. It uses your own account.", agent.name());
    let agent_started = Instant::now();
    let report = in_span("agent", || agent.work(&repo.root, &prompt));
    let agent_time = agent_started.elapsed();
    let end = snapshot(&repo.root)?;
    let changes = Changes { start, end };
    let (outcome, usage) = match report {
        Ok(report) => {
            println!("{}\n", report.answer.trim_end());
            (judge(repo, &changes, &mut tests)?, report.usage)
        }
        Err(problem) => {
            println!("{problem:#}\n");
            (Outcome::Lost(Loss::Unfinished), None)
        }
    };
    show_outcome(repo, order, &outcome)?;
    let times = Times {
        total: started.elapsed(),
        agent: agent_time,
        tests: tests.time,
    };
    println!("{}", times.describe(usage.as_ref()));
    advise(&advice(repo, order, &changes, &outcome)?);

    let mut facts = Facts::new();
    add_order(&mut facts, repo, order);
    facts.add("codling.agent", agent.name().to_string());
    facts.add("codling.tests", if tests.exist() { "run" } else { "none" });
    facts.add("codling.files_changed", changes.paths(repo)?.len() as f64);
    add_outcome(&mut facts, &outcome);
    times.add_to(&mut facts, usage.as_ref());
    facts.send("codling.fix");
    Ok(match outcome {
        Outcome::Won(_) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    })
}

struct Times {
    total: Duration,
    agent: Duration,
    tests: Duration,
}

impl Times {
    fn describe(&self, usage: Option<&Usage>) -> String {
        let mut text = format!(
            "Took {}: the agent {}, your tests {}.",
            clock(self.total),
            clock(self.agent),
            clock(self.tests)
        );
        if let Some(usage) = usage {
            text += &format!(" Worth ${:.2} at API prices.", usage.cost);
        }
        text
    }

    fn add_to(&self, facts: &mut Facts, usage: Option<&Usage>) {
        facts.add("codling.seconds", self.total.as_secs_f64());
        facts.add("codling.agent.seconds", self.agent.as_secs_f64());
        facts.add("codling.tests.seconds", self.tests.as_secs_f64());
        if let Some(usage) = usage {
            facts.add("codling.agent.cost_usd", usage.cost);
            facts.add("codling.agent.turns", usage.turns as f64);
            facts.add("codling.agent.tokens_out", usage.tokens_out as f64);
        }
    }
}

fn add_order(facts: &mut Facts, repo: &Repo, order: &WorkOrder) {
    let name = repo.root.file_name().unwrap_or_default();
    facts.add("codling.repo", name.to_string_lossy().into_owned());
    facts.add("codling.kind", order.kind.name());
    facts.add("codling.effort", format!("{:?}", order.effort));
    facts.add("codling.target", format!("{} {}", order.path, order.name));
}

fn add_outcome(facts: &mut Facts, outcome: &Outcome) {
    facts.add("codling.outcome", outcome.name());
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
