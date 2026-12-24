//! Shows how a fix went, and what someone can do now.

use crate::agent::{Attempt, Outcome};
use crate::creature::{draw_hit, progress};
use crate::output::say;
use crate::repo::Repo;
use crate::reports::check::CheckReport;
use crate::screen::{beside, show, use_color};
use anyhow::Result;
use codling_core::{DebtKind, SETTINGS_FILE, WorkOrder};
use codling_pet::{Feeling, Form, Story, draw_creature};

pub(super) fn show_outcome(repo: &Repo, order: &WorkOrder, outcome: &Outcome) -> Result<()> {
    let story = repo.story()?;
    match outcome {
        Outcome::Won(report) => {
            if let Some(hit) = report.comparison.best_hit() {
                show(&draw_hit(hit, use_color()))?;
            }
            match &story {
                Some(story) => celebrate(repo, story, report),
                None => Ok(()),
            }
        }
        Outcome::Unchanged | Outcome::Planned => {
            say!("The agent changed nothing. Its reason is above.");
            Ok(())
        }
        Outcome::Lost(loss) => mourn(story.as_ref(), order, &loss.reason()),
    }
}

/// What to do now, as a label and what to run or change.
pub(super) fn advice(
    repo: &Repo,
    order: &WorkOrder,
    attempt: &Attempt,
) -> Result<Vec<(&'static str, String)>> {
    let Attempt {
        changes, outcome, ..
    } = attempt;
    let mut advice = Vec::new();
    if !changes.paths(repo)?.is_empty() {
        let is_won = matches!(outcome, Outcome::Won(_));
        advice.extend(changes.look_and_undo(is_won));
    }
    match outcome {
        Outcome::Won(_) => {
            if repo.settings.test.is_none() {
                let setting =
                    format!("put test = \"...\" at the top of {SETTINGS_FILE}, no tests ran");
                advice.push(("Be safer next time", setting));
            }
            advice.push(("Fight the next one", "codling fix".into()));
        }
        Outcome::Unchanged | Outcome::Planned | Outcome::Lost(_) => {
            let other = DebtKind::ALL.into_iter().find(|kind| *kind != order.kind);
            if let Some(kind) = other {
                let command = format!("codling fix --kind {}", kind.name());
                advice.push(("Fight something else", command));
            }
            let setting = format!(
                "put ignore = [\"{}\"] at the top of {SETTINGS_FILE}",
                order.path
            );
            advice.push(("Never fix this file", setting));
        }
    }
    Ok(advice)
}

fn celebrate(repo: &Repo, before: &Story, report: &CheckReport) -> Result<()> {
    let after = repo.story_if_landed()?;
    let after = after.as_ref().unwrap_or(before);
    let beaten = report.comparison.debt_before.total() - report.comparison.debt_after.total();
    let news = if after.form != before.form && before.form == Form::Sproutling {
        format!("Once this lands, {} evolves!", before.name)
    } else {
        "Once this lands:".into()
    };
    let text = [
        after.title(),
        format!("\"{}\"", Feeling::Proud.say(beaten as usize)),
        String::new(),
        news,
        progress(after),
    ];
    let picture = draw_creature(after, Feeling::Proud, 0);
    show(&beside(&picture, use_color(), &text))
}

fn mourn(story: Option<&Story>, order: &WorkOrder, reason: &str) -> Result<()> {
    if let Some(story) = story {
        let text = [
            story.title(),
            format!("\"{}\"", Feeling::Hurt.say(order.debt as usize)),
        ];
        let picture = draw_creature(story, Feeling::Hurt, 0);
        show(&beside(&picture, use_color(), &text))?;
    }
    say!("{reason}");
    Ok(())
}
