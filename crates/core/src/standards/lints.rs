//! Lints are run by whoever uses this crate, and counted here.

use super::standard::Finder;
use super::{Place, Standard, Standards, Way, place};
use crate::paths::is_test;
use std::collections::BTreeSet;

/// Tools whose lints can be banned, by how the names start.
const LINTERS: [&str; 2] = ["clippy::", "rust::"];

/// Something that a lint found, with its full name, such as `clippy::unwrap_used`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LintFinding {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub lint: String,
}

pub(super) fn is_lint_name(name: &str) -> bool {
    LINTERS.iter().any(|linter| name.starts_with(linter))
}

impl Way {
    pub fn is_lint(&self) -> bool {
        matches!(self.finder, Finder::Lint)
    }
}

impl Standards {
    /// Lints that standards are about, with those that include tests apart.
    pub fn lints(&self, include_tests: bool) -> BTreeSet<&str> {
        let standards = self.all.iter();
        let standards = standards.filter(|s| s.includes_tests() == include_tests);
        let ways = standards.flat_map(|s| &s.ways).filter(|w| w.is_lint());
        ways.map(|w| w.name.as_str()).collect()
    }

    pub fn is_lint(&self, place: &Place) -> bool {
        let mut ways = self.find(&place.standard).into_iter().flat_map(|s| &s.ways);
        ways.any(|w| w.name == place.way && w.is_lint())
    }

    pub fn places_of_lints(&self, found: &[LintFinding], include_tests: bool) -> Vec<Place> {
        let mut places = Vec::new();
        for standard in &self.all {
            if standard.includes_tests() == include_tests {
                places.extend(found.iter().filter_map(|one| place_of(standard, one)));
            }
        }
        places
    }
}

fn place_of(standard: &Standard, found: &LintFinding) -> Option<Place> {
    let way = standard
        .ways
        .iter()
        .find(|w| w.is_lint() && w.name == found.lint)?;
    let applies = standard.applies_to(&found.path, is_test(&found.path));
    applies.then(|| place(standard, way, &found.path, found.line))
}
