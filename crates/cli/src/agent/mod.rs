//! Sends a coding agent to change a codebase, and finds out whether it worked.

mod attempt;
mod changes;
mod checks;
mod codemod;
mod instructions;
mod judge;
mod lints;
mod program;
mod run_tests;
mod stream;

pub(crate) use attempt::{Attempt, Task};
pub(crate) use changes::Changes;
pub(crate) use checks::run_checks;
pub(crate) use codemod::Codemod;
pub(crate) use instructions::{describe, is_outdated, sync};
pub(crate) use judge::{Goal, Outcome};
pub(crate) use lints::{lint_places, places, places_in_commit};
pub(crate) use program::Agent;
pub(crate) use run_tests::Tests;

/// How to find and choose a codebase's standard.
pub(crate) const SKILL: &str = include_str!("../../skills/steer-codebase/SKILL.md");
