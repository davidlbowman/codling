use super::judge::{Loss, judge};
use super::program::clock;
use super::stream::Usage;
use super::{Agent, Changes, Goal, Outcome, Tests};
use crate::output::say;
use crate::repo::Repo;
use crate::trace::{Facts, in_span};
use anyhow::Result;
use codling_core::snapshot;
use std::time::{Duration, Instant};

pub(crate) struct Task<'a> {
    pub goal: Goal,
    pub prompt: &'a str,
    /// A snapshot from right before.
    pub start: String,
}

/// What came of sending an agent.
pub(crate) struct Attempt {
    pub changes: Changes,
    pub outcome: Outcome,
    agent: String,
    agent_time: Duration,
    usage: Option<Usage>,
}

impl Attempt {
    /// Leaves the changes uncommitted, so a person decides what to keep.
    pub(crate) fn make(repo: &Repo, agent: &Agent, tests: &mut Tests, task: Task) -> Result<Self> {
        say!("Sending in {}. It uses your own account.", agent.name());
        let started = Instant::now();
        let report = in_span("agent", || agent.work(&repo.root, task.prompt));
        let agent_time = started.elapsed();
        let end = snapshot(&repo.root)?;
        let changes = Changes {
            start: task.start,
            end,
        };
        let (outcome, usage) = match report {
            Ok(report) => {
                say!("{}\n", report.answer.trim_end());
                (judge(repo, task.goal, &changes, tests)?, report.usage)
            }
            Err(problem) => {
                say!("{problem:#}\n");
                (Outcome::Lost(Loss::Unfinished), None)
            }
        };
        Ok(Self {
            changes,
            outcome,
            agent: agent.name().to_string(),
            agent_time,
            usage,
        })
    }

    pub(crate) fn describe_time(&self, total: Duration, tests: &Tests) -> String {
        format!(
            "Took {}: the agent {}, your tests {}.",
            clock(total),
            clock(self.agent_time),
            clock(tests.time)
        )
    }

    pub(crate) fn facts(&self, repo: &Repo, total: Duration, tests: &Tests) -> Result<Facts> {
        let mut facts = Facts::new();
        facts.add("codling.repo", repo.name());
        facts.add("codling.agent", self.agent.clone());
        facts.add("codling.tests", if tests.exist() { "run" } else { "none" });
        let files = self.changes.paths(repo)?.len();
        facts.add("codling.files_changed", files as f64);
        facts.add("codling.outcome", self.outcome.name());
        facts.add("codling.seconds", total.as_secs_f64());
        facts.add("codling.agent.seconds", self.agent_time.as_secs_f64());
        facts.add("codling.tests.seconds", tests.time.as_secs_f64());
        if let Some(usage) = &self.usage {
            facts.add("codling.agent.cost_usd", usage.cost);
            facts.add("codling.agent.turns", usage.turns as f64);
            facts.add("codling.agent.tokens_out", usage.tokens_out as f64);
        }
        Ok(facts)
    }
}
