use crate::creature::Home;
use crate::repo::Repo;
use crate::screen::{show, use_color};
use anyhow::Result;

/// Shows the codling, how it feels, and who it is fighting.
pub(crate) fn run(repo: &Repo) -> Result<()> {
    show(&Home::read(repo)?.draw(0, use_color()))
}
