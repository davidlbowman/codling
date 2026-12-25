//! Everything that is different between languages, with one file for each.
//!
//! The rest of core asks [`Language::rules`] and never names a language. To add
//! one, write its file and list it in [`Language`]. The compiler then asks for
//! whatever is missing.

mod csharp;
mod go;
mod names;
mod python;
mod rattle;
mod reach;
mod rules;
mod rust;
mod script;
mod syntax;

pub(crate) use names::{Exports, Form, Layout, Name, NameRules, Outline, Scope};
pub use reach::Reach;
pub use rules::Import;
pub(crate) use rules::{ImportStyle, RenamedImports, Rules};
pub(crate) use syntax::{bytes, first_line, is_comment, text, text_lossy};

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    CSharp,
    Go,
    JavaScript,
    Python,
    /// Rust with proofs in it.
    Rattle,
    Rust,
    TypeScript,
    Tsx,
    /// Source code we recognize but cannot parse. Only its size is measured.
    Other,
}

/// Files of [`Language::Other`].
const OTHER_EXTENSIONS: [&str; 30] = [
    "c", "h", "cc", "cpp", "cxx", "hh", "hpp", "java", "kt", "kts", "rb", "php", "swift", "scala",
    "dart", "ex", "exs", "erl", "hs", "lua", "ml", "zig", "sh", "vue", "svelte", "s", "S", "pyx",
    "pxd", "antt",
];

impl Language {
    const PARSED: [Self; 8] = [
        Self::CSharp,
        Self::Go,
        Self::JavaScript,
        Self::Python,
        Self::Rattle,
        Self::Rust,
        Self::TypeScript,
        Self::Tsx,
    ];

    /// How to read it, unless we cannot parse it.
    pub(crate) fn rules(self) -> Option<&'static Rules> {
        Some(match self {
            Self::CSharp => &csharp::RULES,
            Self::Go => &go::RULES,
            Self::JavaScript => &script::JAVASCRIPT,
            Self::Python => &python::RULES,
            Self::Rattle => &rattle::RULES,
            Self::Rust => &rust::RULES,
            Self::TypeScript => &script::TYPESCRIPT,
            Self::Tsx => &script::TSX,
            Self::Other => return None,
        })
    }

    /// The rules of every language we can parse.
    pub(crate) fn all_rules() -> impl Iterator<Item = &'static Rules> {
        Self::PARSED.into_iter().filter_map(Self::rules)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        let extension = path.as_ref().extension()?.to_str()?;
        let is_its_own = |language: &Self| {
            let rules = language.rules();
            rules.is_some_and(|r| r.extensions.contains(&extension))
        };
        let parsed = Self::PARSED.into_iter().find(is_its_own);
        parsed.or_else(|| OTHER_EXTENSIONS.contains(&extension).then_some(Self::Other))
    }

    pub fn is_parsed(self) -> bool {
        self != Self::Other
    }

    /// What people would call it. TSX is TypeScript with markup in it.
    pub fn family(self) -> Self {
        match self {
            Self::Tsx => Self::TypeScript,
            other => other,
        }
    }
}
