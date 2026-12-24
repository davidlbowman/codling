//! A codebase's own best practices, as rules the team chose. Breaking one does
//! not change power, because a standard is a choice and debt is not.

mod adapter;
mod rule;

pub use rule::Rule;

use crate::paths::is_test;
use crate::scan::{read_commit, read_disk};
use crate::source::parse;
use crate::{Language, Settings};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

/// Which rules a codebase follows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StandardSettings {
    /// Names of built-in adapters, or paths to your own.
    pub adapters: Vec<String>,
    /// Turns single rules on or off.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub rules: BTreeMap<String, bool>,
}

impl StandardSettings {
    pub(crate) fn is_empty(&self) -> bool {
        self.adapters.is_empty() && self.rules.is_empty()
    }
}

/// The rules that are turned on, ready to use.
#[derive(Debug, Default)]
pub struct Standard {
    pub rules: Vec<Rule>,
}

/// A place that breaks a rule.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Violation {
    pub rule: String,
    pub path: String,
    pub line: usize,
}

/// How many places break a rule, in two versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuleChange {
    pub rule: String,
    pub before: usize,
    pub after: usize,
}

impl Standard {
    /// Reads the adapters that the settings name.
    pub fn read(root: &Path, settings: &Settings) -> io::Result<Self> {
        let rules = adapter::read_rules(root, &settings.standard)?;
        Ok(Self { rules })
    }

    /// Names of the adapters that come with Codling.
    pub fn built_in() -> impl Iterator<Item = &'static str> {
        adapter::BUILT_IN.iter().map(|(name, _)| *name)
    }

    /// Violations in the files on disk, by rule and then by place.
    pub fn check_disk(&self, root: &Path, settings: &Settings) -> io::Result<Vec<Violation>> {
        self.check(|| read_disk(root, settings, |path, source| self.check_file(path, source)))
    }

    /// Violations in a commit. The rules are still the current ones.
    pub fn check_commit(
        &self,
        root: &Path,
        commit: &str,
        settings: &Settings,
    ) -> io::Result<Vec<Violation>> {
        self.check(|| {
            read_commit(root, commit, settings, |path, source| {
                self.check_file(path, source)
            })
        })
    }

    /// Nothing is read if there are no rules.
    fn check(
        &self,
        read: impl FnOnce() -> io::Result<Vec<Vec<Violation>>>,
    ) -> io::Result<Vec<Violation>> {
        if self.rules.is_empty() {
            return Ok(Vec::new());
        }
        let mut violations = read()?.concat();
        violations.sort();
        Ok(violations)
    }

    fn check_file(&self, path: &str, source: &[u8]) -> Vec<Violation> {
        let Some(language) = Language::from_path(path) else {
            return Vec::new();
        };
        let in_tests = is_test(path);
        let applies = |rule: &&Rule| rule.applies_to(path, language, in_tests);
        let rules: Vec<&Rule> = self.rules.iter().filter(applies).collect();
        if rules.is_empty() {
            return Vec::new();
        }
        let Some(tree) = parse(language, source) else {
            return Vec::new();
        };
        let violations = rules.into_iter().flat_map(|rule| {
            let lines = rule.broken_lines(tree.root_node(), language, source);
            lines.into_iter().map(|line| Violation {
                rule: rule.id.clone(),
                path: path.to_string(),
                line,
            })
        });
        violations.collect()
    }
}

/// Rules that are broken more or less often than before. Counts, not places, so
/// that moving code changes nothing.
pub fn compare_rules(before: &[Violation], after: &[Violation]) -> Vec<RuleChange> {
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for violation in before {
        counts.entry(&violation.rule).or_default().0 += 1;
    }
    for violation in after {
        counts.entry(&violation.rule).or_default().1 += 1;
    }
    let changed = counts.into_iter().filter(|(_, (b, a))| b != a);
    changed
        .map(|(rule, (before, after))| RuleChange {
            rule: rule.to_string(),
            before,
            after,
        })
        .collect()
}
