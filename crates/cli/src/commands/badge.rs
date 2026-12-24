use crate::output::print;
use crate::repo::Repo;
use anyhow::{Context, Result};
use codling_pet::{Feeling, draw_creature, render_svg};

/// Prints the codling as SVG.
pub(crate) fn run(repo: &Repo) -> Result<()> {
    let story = repo.story()?.context("run `codling init` first")?;
    let sprite = draw_creature(&story, Feeling::from(story.mood), 0);
    let svg = render_svg(&sprite, &story.title(), story.power, &story.reason);
    print(|out| Ok(write!(out, "{svg}")?))
}
