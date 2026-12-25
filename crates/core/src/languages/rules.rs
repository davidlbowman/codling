use super::Reach;
use super::names::NameRules;
use rustc_hash::FxHashMap;
use std::borrow::Cow;
use tree_sitter::Node;

/// Real names, by the names that a file gives them.
pub(crate) type RenamedImports<'s> = FxHashMap<&'s [u8], &'s [u8]>;

/// What Codling has to know about a language. There are no defaults, so a new
/// language cannot forget one.
pub(crate) struct Rules {
    pub extensions: &'static [&'static str],
    /// Files that say where a package is. One that starts with a dot is an
    /// ending, such as `.csproj`.
    pub manifests: &'static [&'static str],
    /// How the names of generated files end.
    pub generated_names: &'static [&'static str],
    /// Parts of a path that only tests have, besides the ones most languages use.
    pub test_paths: &'static [&'static str],
    pub grammar: fn() -> tree_sitter::Language,
    /// Changes the source to what the grammar can read. Every line and column
    /// has to stay where it was.
    pub before_parsing: fn(&[u8]) -> Cow<'_, [u8]>,
    /// Does this node start a function that is measured on its own?
    ///
    /// Closures, lambdas and one-expression arrow functions count toward the
    /// function that contains them.
    pub is_function: fn(Node) -> bool,
    /// Kinds of nodes that add a path through the function.
    pub decisions: &'static [&'static str],
    /// Operators that add one too, but only inside these parents.
    pub operators: &'static [&'static str],
    pub operator_parents: &'static [&'static str],
    /// Kinds of nodes that put their contents one level deeper.
    pub nesting: &'static [&'static str],
    /// A kind that does so unless its parent is of the second kind. `else if`
    /// continues a chain, so it stays at the level of the first `if`.
    pub nesting_unless_in: Option<(&'static str, &'static str)>,
    /// The function's own name, if it has one.
    pub function_name: fn(Node, &[u8]) -> Option<String>,
    /// For a class or similar, the field with the name that its methods get.
    pub scope_field: fn(&str) -> Option<&'static str>,
    /// For something that a nameless function can be assigned to, the field with
    /// the name it gets from that.
    pub assigned_field: fn(&str) -> Option<&'static str>,
    /// Is this a test, going by its attributes and the code around it?
    pub is_test: fn(Node, &[Node], &[u8]) -> bool,
    /// Does an underscore in front mean private? In most languages it says that
    /// being unused is on purpose.
    pub underscore_is_private: bool,
    /// Who could be calling a function with this name, inside these ancestors?
    pub reach: fn(Node, &str, &[Node], &[u8]) -> Reach,
    /// Is this identifier a field or type, which copies would share, going by
    /// its parent? Only for grammars that do not say so themselves.
    pub is_shared_name: fn(Node, &Node) -> bool,
    /// Kinds of nodes that import something, at the top of a file.
    pub import_kinds: &'static [&'static str],
    /// What imports at the top of the file are really called, by the name they get
    /// there, as in `import { a as b }`. Queries look for the real name.
    pub renamed_imports: for<'s> fn(Node, &'s [u8]) -> RenamedImports<'s>,
    /// Which standards of the library are about this language, by how their names
    /// start.
    pub library: &'static [&'static str],
    /// How to find out what a name refers to, if we can.
    pub names: Option<NameRules>,
    /// Imports at the top of the file that could form a cycle.
    pub imports: fn(Node, &[u8]) -> Vec<Import>,
    pub import_style: ImportStyle,
}

impl Rules {
    pub(crate) fn is_decision(&self, kind: &str, parent: &str) -> bool {
        self.decisions.contains(&kind)
            || self.operators.contains(&kind) && self.operator_parents.contains(&parent)
    }

    pub(crate) fn is_nesting(&self, kind: &str, parent: &str) -> bool {
        self.nesting.contains(&kind)
            || self
                .nesting_unless_in
                .is_some_and(|(own, outer)| kind == own && parent != outer)
    }
}

/// What an import calls another file.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImportStyle {
    /// A path from here, such as `./cart`.
    Path,
    /// The name of a module, such as `shop.cart`.
    Module,
}

/// An import that runs when the file is loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    /// As written, such as `./cart` or `..shop.cart`.
    pub from: String,
    /// What it takes from there. Empty when it takes the whole module.
    pub names: Vec<String>,
    pub line: usize,
}

// Answers that several languages share.

pub(super) fn as_written(source: &[u8]) -> Cow<'_, [u8]> {
    Cow::Borrowed(source)
}

pub(super) fn no_field(_kind: &str) -> Option<&'static str> {
    None
}

pub(super) fn never_a_test(_: Node, _: &[Node], _: &[u8]) -> bool {
    false
}

pub(super) fn grammar_says(_: Node, _: &Node) -> bool {
    false
}

/// For languages where nobody needed it yet.
pub(super) fn no_renamed_imports<'s>(_: Node, _: &'s [u8]) -> RenamedImports<'s> {
    FxHashMap::default()
}

/// For languages where files cannot import each other, or where it does no harm.
pub(super) fn no_cycles(_: Node, _: &[u8]) -> Vec<Import> {
    Vec::new()
}
