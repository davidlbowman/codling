use crate::output::print;
use crate::repo::Repo;
use crate::screen::{beside, use_color};
use anyhow::{Context, Result, ensure};
use codling_core::{SETTINGS_FILE, format_power, git, tracked_branch};
use codling_pet::{Feeling, draw_creature};

/// Writes `codling.toml`, so that the whole team shares one codling.
pub(crate) fn run(mut repo: Repo, name: Option<String>, back: usize) -> Result<()> {
    ensure!(
        repo.settings.since.is_none(),
        "it already hatched. Its story is in {SETTINGS_FILE}"
    );
    repo.settings.since = Some(commit_back(&repo, back)?);
    repo.settings.name = name.or(repo.settings.name);
    // Reading the story first means a failure leaves nothing behind.
    let story = repo.story()?.context("there are no commits yet")?;
    repo.settings.name = Some(story.name.clone());
    repo.settings.write(&repo.root)?;

    let text = [
        format!("It's {}!", story.title()),
        format!("Power {}", format_power(story.power)),
        String::new(),
        format!("It lives in {SETTINGS_FILE}. Commit that only if you want to share it."),
    ];
    print(|out| {
        writeln!(out, "\nThe egg cracks open...\n")?;
        for line in beside(
            &draw_creature(&story, Feeling::Proud, 0),
            use_color(),
            &text,
        ) {
            writeln!(out, "{line}")?;
        }
        writeln!(out)?;
        Ok(())
    })
}

/// The commit this many steps back, or the first one.
fn commit_back(repo: &Repo, steps: usize) -> Result<String> {
    let branch = tracked_branch(&repo.root, &repo.settings);
    let max = format!("--max-count={}", steps + 1);
    let args = ["rev-list", "--first-parent", &max, &branch, "--"];
    let commits =
        git(&repo.root, &args).context("a codling needs a git repo with at least one commit")?;
    let last = commits.lines().last();
    Ok(last.context("there are no commits yet")?.to_string())
}
