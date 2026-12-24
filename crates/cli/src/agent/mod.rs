//! Sends a coding agent to change a codebase, and finds out whether it worked.

mod attempt;
mod changes;
mod checks;
mod codemod;
mod instructions;
mod judge;
mod program;
mod run_tests;
mod stream;

pub use attempt::{Attempt, Task};
pub use changes::Changes;
pub use checks::run_checks;
pub use codemod::Codemod;
pub use instructions::{describe, is_outdated, sync};
pub use judge::{Goal, Outcome};
pub use program::Agent;
pub use run_tests::Tests;

/// How to find and choose a codebase's standard.
pub const SKILL: &str = include_str!("../../skills/steer-codebase/SKILL.md");
