use super::check::{CheckReport, check};
use super::next::{NextReport, find_work};
use crate::args::NextQuery;
use crate::output::print;
use crate::repo::Repo;
use crate::screen::{bar, beside, sparkline, use_color, what_now};
use anyhow::Result;
use codling_core::{Change, Comparison, WorkOrder, format_debt, format_power};
use codling_pet::{Feeling, Form, Mood, Story, draw_creature, draw_egg, draw_foe, foe_name};
use codling_telemetry::join;

use std::cmp::Ordering;

const FULL_HEALTH: u64 = 1000;

/// Shows the codling, how it feels, and who it is fighting.
pub fn run(repo: &Repo) -> Result<()> {
    let home = Home::read(repo)?;
    print(|out| {
        writeln!(out)?;
        for line in home.draw(0, use_color()) {
            writeln!(out, "{line}")?;
        }
        writeln!(out)?;
        Ok(())
    })
}

/// Everything on the screen except the animation.
pub struct Home {
    story: Option<Story>,
    work: NextReport,
    /// Missing if there is no commit to compare with.
    changes: Option<CheckReport>,
}

impl Home {
    pub fn read(repo: &Repo) -> Result<Self> {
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
    pub fn draw(&self, beat: usize, color: bool) -> Vec<String> {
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
        } else if changes.and_then(best_hit).is_some() {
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
        if let Some(hit) = changes.and_then(best_hit) {
            draw_hit(hit, color)
        } else if let Some(order) = self.work.work_orders.first() {
            draw_next_foe(order, color)
        } else {
            vec!["No foes left. Your codling is thriving.".into()]
        }
    }
}

fn draw_unhatched(power: u64, color: bool) -> Vec<String> {
    let text = [
        "An egg!".into(),
        String::new(),
        format!("Power  {}", bar(power, color)),
    ];
    beside(&draw_egg(), color, &text)
}

fn draw_story(story: &Story, feeling: Feeling, beat: usize, color: bool) -> Vec<String> {
    let state = match (story.mood, feeling) {
        (Mood::Corrupted, _) => "Feels corrupted. Fix some debt to bring it back",
        (Mood::Happy | Mood::Fine, Feeling::Hurt) => "Your uncommitted changes hurt it",
        (Mood::Fine | Mood::Tired, Feeling::Proud) => "Your uncommitted changes make it proud",
        (Mood::Happy, _) => "Feels happy",
        (Mood::Fine, _) => "Feels fine",
        (Mood::Tired, _) => "Feels tired",
    };
    let text = [
        story.title(),
        format!("\"{}\"", feeling.say(story.powers.len())),
        String::new(),
        state.into(),
        story.reason.clone(),
        String::new(),
        format!("Power  {}", bar(story.power, color)),
        format!("       {}", sparkline(&story.powers)),
        progress(story),
    ];
    beside(&draw_creature(story, feeling, beat), color, &text)
}

pub fn progress(story: &Story) -> String {
    let beaten = format_debt(story.beaten);
    if story.form == Form::Sproutling {
        let needed = format_debt(story.needed);
        format!("Beaten {beaten} of {needed} debt until it evolves")
    } else {
        format!("Beaten {beaten} debt")
    }
}

/// The largest improvement, unless it was undone elsewhere.
pub fn best_hit(changes: &Comparison) -> Option<&Change> {
    let landed = changes.debt_after.total() < changes.debt_before.total();
    changes.better.first().filter(|_| landed)
}

pub fn draw_hit(hit: &Change, color: bool) -> Vec<String> {
    let place = format!("{}  {}", hit.path, hit.name);
    let left = FULL_HEALTH * hit.after / hit.before.max(1);
    let ending = if hit.after == 0 {
        "Defeated! Land it on the main branch to keep the win."
    } else {
        "Your changes landed a hit. Keep going!"
    };
    let text = [
        foe_name(hit.kind).into(),
        place.trim_end().into(),
        String::new(),
        format!("HP     {}", bar(left, color)),
        ending.into(),
    ];
    beside(&draw_foe(hit.kind), color, &text)
}

pub fn draw_next_foe(order: &WorkOrder, color: bool) -> Vec<String> {
    let mut text = vec![
        format!("{} blocks the way!", foe_name(order.kind)),
        format!("{}:{}  {}", order.path, order.line, order.name),
    ];
    text.extend(order.why.iter().take(2).cloned());
    text.extend([String::new(), format!("HP     {}", bar(FULL_HEALTH, color))]);
    beside(&draw_foe(order.kind), color, &text)
}
