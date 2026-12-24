use super::home::best_hit;
use crate::output::print;
use crate::repo::Repo;
use crate::screen::{beside, use_color};
use anyhow::Result;
use codling_core::{
    Assessment, Change, CommitScanner, Comparison, compare, format_debt, format_power, git,
};
use codling_pet::{Feeling, draw_creature, foe_name};
use std::cmp::Ordering;

/// Shows how the codling feels about the last commit. Says nothing if the commit
/// did not change any debt, or if there is no codling.
pub fn run(repo: &Repo) -> Result<()> {
    if repo.settings.since.is_none() {
        return Ok(());
    }
    // The first commit has nothing before it.
    let Ok(parent) = git(&repo.root, &["rev-parse", "--verify", "-q", "HEAD^"]) else {
        return Ok(());
    };
    let changes = compare_commits(repo, &parent, "HEAD")?;
    let (feeling, change) = match changes.debt_after.total().cmp(&changes.debt_before.total()) {
        Ordering::Less => (Feeling::Proud, best_hit(&changes)),
        Ordering::Greater => (Feeling::Hurt, changes.worse.first()),
        Ordering::Equal => return Ok(()),
    };
    let Some(story) = repo.story()? else {
        return Ok(());
    };
    let commits: usize = git(&repo.root, &["rev-list", "--count", "HEAD"])?.parse()?;
    let mut text = vec![
        story.title(),
        format!("\"{}\"", feeling.say(commits)),
        String::new(),
        format!(
            "Power {} -> {}",
            format_power(changes.power_before),
            format_power(changes.power_after)
        ),
    ];
    text.extend(change.map(describe));
    print(|out| {
        writeln!(out)?;
        for line in beside(&draw_creature(&story, feeling, 0), use_color(), &text) {
            writeln!(out, "{line}")?;
        }
        writeln!(out)?;
        Ok(())
    })
}

fn compare_commits(repo: &Repo, before: &str, after: &str) -> Result<Comparison> {
    let mut scanner = CommitScanner::default();
    let before = scanner.scan(&repo.root, before, &repo.settings)?;
    let after = scanner.scan(&repo.root, after, &repo.settings)?;
    let limits = &repo.settings.limits;
    Ok(compare(
        &Assessment::new(&before, limits),
        &Assessment::new(&after, limits),
    ))
}

fn describe(change: &Change) -> String {
    let verb = match (change.before, change.after) {
        (0, _) => "appeared in",
        (_, 0) => "is gone from",
        (before, after) if after > before => "grew in",
        _ => "shrank in",
    };
    let place = format!("{} {}", change.path, change.name);
    let amount = format_debt(change.before.abs_diff(change.after));
    format!(
        "{} {verb} {} ({amount} debt)",
        foe_name(change.kind),
        place.trim_end()
    )
}
