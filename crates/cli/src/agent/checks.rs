//! Runs what other tools check for a standard.

use super::run_tests::run_command;
use crate::repo::Repo;
use anyhow::Result;
use codling_core::Standards;

/// A standard that is not held, and what its command said.
pub(crate) struct FailedCheck {
    pub standard: String,
    pub output: String,
}

/// Runs the `check` of every standard.
pub(crate) fn run_checks(repo: &Repo, standards: &Standards) -> Result<Vec<FailedCheck>> {
    let mut failed = Vec::new();
    for standard in &standards.all {
        let Some(command) = &standard.check else {
            continue;
        };
        if let Some(output) = run_command(repo, command)? {
            failed.push(FailedCheck {
                standard: standard.name.clone(),
                output,
            });
        }
    }
    Ok(failed)
}
