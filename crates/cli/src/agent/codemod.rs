//! Moves old code to the chosen way without an agent.

use super::Tests;
use crate::repo::Repo;
use anyhow::Result;
use codling_core::{Rewritten, Standards};
use std::fs;

pub struct Codemod {
    files: Vec<(Rewritten, Vec<u8>)>,
}

impl Codemod {
    /// Works out what would move. Nothing is written yet.
    pub fn plan(repo: &Repo, standards: &Standards, name: &str) -> Result<Self> {
        let new = standards.rewrite(name, &repo.root, &repo.settings)?;
        let with_old = |file: Rewritten| {
            let old = fs::read(repo.root.join(&file.path))?;
            Ok((file, old))
        };
        let files = new.into_iter().map(with_old).collect::<Result<_>>()?;
        Ok(Self { files })
    }

    pub fn moved(&self) -> usize {
        self.files.iter().map(|(file, _)| file.moved).sum()
    }

    /// Each file, and how many places moved in it.
    pub fn files(&self) -> impl Iterator<Item = (&str, usize)> {
        let files = self.files.iter();
        files.map(|(file, _)| (file.path.as_str(), file.moved))
    }

    pub fn write(&self, repo: &Repo) -> Result<()> {
        for (file, _) in &self.files {
            fs::write(repo.root.join(&file.path), &file.text)?;
        }
        Ok(())
    }

    /// Writes it, and puts everything back if the tests fail.
    pub fn write_if_tests_pass(&self, repo: &Repo, tests: &mut Tests) -> Result<bool> {
        self.write(repo)?;
        let passed = tests.pass(repo);
        if !matches!(passed, Ok(true)) {
            for (file, old) in &self.files {
                fs::write(repo.root.join(&file.path), old)?;
            }
        }
        passed
    }
}
