use crate::repo::Repo;
use anyhow::{Context, Result, ensure};
use std::fs;

pub const SKILL: &str = include_str!("../../../../skills/steer-codebase/SKILL.md");
const PATH: &str = ".claude/skills/steer-codebase/SKILL.md";

/// Gives this repo a skill for finding and choosing its own standard.
pub fn run(repo: &Repo) -> Result<()> {
    let path = repo.root.join(PATH);
    // Teams can change their copy, so it is never replaced.
    ensure!(
        !path.exists(),
        "this repo already has it, in {PATH}. Delete that first to get a new one"
    );
    fs::create_dir_all(path.parent().context("the skill has a directory")?)?;
    fs::write(&path, SKILL)?;
    println!(
        "Your agent can now help you choose a standard. The skill is in {PATH}.\n\n\
         What now?\n  \
         Start Claude Code here and type   /steer-codebase\n  \
         Or with another agent, ask it to  follow {PATH}"
    );
    Ok(())
}
