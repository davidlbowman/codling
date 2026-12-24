//! What a file says about names: which ones it defines, imports and uses.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use tree_sitter::Node;

/// How to follow names in a language. Without this, Codling refuses rules about
/// names rather than guess.
pub(crate) struct NameRules {
    /// What stands between the parts of a name.
    pub separator: &'static str,
    pub outline: fn(Node, &[u8]) -> Outline,
    /// The module a file is, going by its path within its package.
    pub module: fn(&str) -> Vec<String>,
    /// What a package is called in code, going by its manifest.
    pub package: fn(&str) -> Option<String>,
    /// The full path of a name that needs no import, if this is one.
    pub built_in: fn(&Name) -> Option<Vec<String>>,
    /// Other paths of the same thing get one spelling.
    pub same_as: fn(&mut [String]),
}

#[derive(Debug, Default)]
pub(crate) struct Outline {
    /// The first is the file itself. Others come after the one they are in.
    pub scopes: Vec<Scope>,
    pub names: Vec<Name>,
}

/// A module, or a block with its own imports or items.
#[derive(Debug, Default)]
pub(crate) struct Scope {
    pub parent: Option<usize>,
    /// Names of the modules around it in this file, or nothing for a block.
    pub module: Option<Vec<String>>,
    pub items: BTreeSet<String>,
    /// Paths by the name they have here.
    pub imports: BTreeMap<String, Vec<String>>,
    /// Paths of which everything is imported.
    pub globs: Vec<Vec<String>>,
}

/// A place that names something.
#[derive(Debug)]
pub(crate) struct Name {
    /// As written, in parts.
    pub path: Vec<String>,
    pub scope: usize,
    pub line: usize,
    pub range: Range<usize>,
    pub is_macro: bool,
    pub in_test: bool,
    /// Imports everything that is directly in the path.
    pub is_glob: bool,
    /// For an import, what to delete to be rid of it. Empty if others can use it
    /// from here.
    pub import: Option<Range<usize>>,
}
