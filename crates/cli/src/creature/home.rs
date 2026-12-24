use super::battle::{draw_hit, draw_next_foe};
use super::story::{draw_story, draw_unhatched};
use crate::args::NextQuery;
use crate::repo::Repo;
use crate::reports::check::{CheckReport, check};
use crate::reports::next::{NextReport, find_work};
use crate::screen::what_now;
use crate::trace::join;
use anyhow::Result;
use codling_core::{Comparison, format_power};
use codling_pet::{Feeling, Story};
use std::cmp::Ordering;

/// Everything on the screen except the animation.
pub(crate) struct Home {
    story: Option<Story>,
    work: NextReport,
    /// Missing if there is no commit to compare with.
    changes: Option<CheckReport>,
}

impl Home {
    pub(crate) fn read(repo: &Repo) -> Result<Self> {
        let query = NextQuery {
            kind: None,
            coverage: None,
            count: 1,
        };
        let ((work, changes), story) = join(
            || join(|| find_work(repo, &query), || check(repo, None).ok()),
            || repo.story(),
        );
        Ok(Self {
            story: story?,
            work: work?,
            changes,
        })
    }

    /// `beat` moves the picture.
    pub(crate) fn draw(&self, beat: usize, color: bool) -> Vec<String> {
        let mut lines = match &self.story {
            Some(story) => draw_story(story, self.feeling(story), beat, color),
            None => draw_unhatched(self.work.power, color),
        };
        lines.push(String::new());
        lines.extend(self.draw_battle(color));
        lines.push(String::new());
        lines.extend(what_now(&self.advice()));
        lines
    }

    /// What you are doing now matters more to it than the past.
    fn feeling(&self, story: &Story) -> Feeling {
        let changes = self.changes.as_ref().map(|c| &c.comparison);
        match changes.map(|c| c.debt_after.total().cmp(&c.debt_before.total())) {
            Some(Ordering::Less) => Feeling::Proud,
            Some(Ordering::Greater) => Feeling::Hurt,
            _ => story.mood.into(),
        }
    }

    fn advice(&self) -> Vec<(&'static str, String)> {
        let mut advice = Vec::new();
        if self.story.is_none() {
            advice.push(("Hatch your egg", "codling init".into()));
        }
        let changes = self.changes.as_ref().map(|c| &c.comparison);
        if let Some(c) = changes.filter(|c| c.debt_after.total() > c.debt_before.total()) {
            let (before, after) = (format_power(c.power_before), format_power(c.power_after));
            let step = format!("codling check   (power {before} -> {after})");
            advice.push(("See what your changes hurt", step));
        } else if changes.and_then(Comparison::best_hit).is_some() {
            advice.push(("Keep your win", "commit your changes".into()));
        }
        if let Some(order) = self.work.work_orders.first() {
            let agent = format!("codling fix     (your agent does it: {})", order.name);
            advice.push(("Fix the worst debt", agent));
            advice.push((
                "Or fix it yourself",
                "codling next    (shows the plan)".into(),
            ));
        }
        if advice.is_empty() {
            advice.push(("Nothing", "go build something".into()));
        }
        advice
    }

    /// The foe is the debt you are working on, or else what to fix next.
    fn draw_battle(&self, color: bool) -> Vec<String> {
        let changes = self.changes.as_ref().map(|c| &c.comparison);
        if let Some(hit) = changes.and_then(Comparison::best_hit) {
            draw_hit(hit, color)
        } else if let Some(order) = self.work.work_orders.first() {
            draw_next_foe(order, color)
        } else {
            vec!["No foes left. Your codling is thriving.".into()]
        }
    }
}
