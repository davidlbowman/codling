//! What a file says about names: which ones it defines, imports and uses.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use tree_sitter::Node;

type Relative = fn(&str, &[String], &[String]) -> Option<Vec<String>>;

/// How to follow names in a language. Without this, Codling refuses rules about
/// names rather than guess.
pub(crate) struct NameRules {
    /// What stands between the parts of a name.
    pub separator: &'static str,
    /// Endings of files with code. Others only describe code that is elsewhere.
    pub extensions: &'static [&'static str],
    pub outline: fn(Node, &[u8]) -> Outline,
    pub layout: Layout,
    /// The full path of one that says where it starts, such as `super::a`. Takes
    /// the path of the file, its module, and what is written there.
    pub relative: Relative,
    /// The full path of a name that nothing in its file explains, if it needs no
    /// import.
    pub unexplained: fn(&[String], Form) -> Option<Vec<String>>,
    /// The full path of a single word that people would call a full name.
    pub full_word: fn(&str) -> Option<Vec<String>>,
    /// Other paths of the same thing get one spelling.
    pub same_as: fn(&mut [String]),
    /// What a rule ends with to be only about names of this form.
    pub form_mark: (&'static str, Form),
    /// Does a name count that only an import of everything could explain, from a
    /// module that is not here?
    pub counts_doubt: bool,
    /// Other languages write names like this too. A rule about them is refused if
    /// there is no code in this language, because it could mean another one.
    pub is_ambiguous: bool,
    /// The line that imports a path. Without this, one name cannot be put in the
    /// place of another.
    pub import_line: Option<fn(&str) -> String>,
}

/// How a file is found by its name in code.
#[derive(Clone, Copy)]
pub(crate) enum Layout {
    Packages {
        /// What a package is called in code, going by its manifest.
        name: fn(&str) -> Option<String>,
        /// The module a file is, going by its path within its package.
        module: fn(&str) -> Vec<String>,
    },
    /// Names are paths from one of the directories that get searched.
    Directories {
        /// The file that makes a directory a package, and stands for it.
        own_file: &'static str,
    },
}

/// What stands around a name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Form {
    #[default]
    Plain,
    Macro,
    /// It is called, or a class is built on it.
    Call,
}

#[derive(Debug, Default)]
pub(crate) struct Outline {
    /// The first is the file itself. Others come after the one they are in.
    pub scopes: Vec<Scope>,
    pub names: Vec<Name>,
    pub exports: Exports,
}

/// What others get from a file when they import everything.
#[derive(Clone, Debug, Default)]
pub(crate) enum Exports {
    #[default]
    Everything,
    Only(BTreeSet<String>),
    /// It is worked out while the program runs.
    Unknown,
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
    pub form: Form,
    pub in_test: bool,
    /// Imports everything that is directly in the path.
    pub is_glob: bool,
    /// For an import, what to delete to be rid of it. Empty if others can use it
    /// from here.
    pub import: Option<Range<usize>>,
}
