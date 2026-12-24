//! The optional `codling.toml` at the top of a repo.

use crate::Limits;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

pub const SETTINGS_FILE: &str = "codling.toml";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// What the team calls its codling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The branch the codling lives on. `main` or `master` if not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// The commit it hatched on. Its story starts here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// Paths to leave out, written as in `.gitignore`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
    /// The command that runs the tests, so `codling fix` can check its work.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<String>,
    /// How to run clippy, for code that does not build with `cargo clippy`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clippy: Option<String>,
    pub limits: Limits,
}

impl Settings {
    pub fn read(root: &Path) -> io::Result<Self> {
        let path = root.join(SETTINGS_FILE);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let settings: Self = toml::from_str(&text)
                    .map_err(|e| io::Error::other(format!("{SETTINGS_FILE}: {e}")))?;
                settings.ignored_paths()?;
                Ok(settings)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn write(&self, root: &Path) -> io::Result<()> {
        let text = toml::to_string(self).map_err(io::Error::other)?;
        std::fs::write(root.join(SETTINGS_FILE), text)
    }

    pub(crate) fn ignored_paths(&self) -> io::Result<PathPatterns> {
        PathPatterns::new(&self.ignore)
    }
}

/// Paths written as in `.gitignore`.
#[derive(Debug)]
pub(crate) struct PathPatterns(Gitignore);

impl PathPatterns {
    pub(crate) fn new(lines: &[String]) -> io::Result<Self> {
        let mut builder = GitignoreBuilder::new("");
        for line in lines {
            builder.add_line(None, line).map_err(io::Error::other)?;
        }
        builder.build().map(Self).map_err(io::Error::other)
    }

    pub(crate) fn matches(&self, path: &str) -> bool {
        self.0.matched_path_or_any_parents(path, false).is_ignore()
    }
}
