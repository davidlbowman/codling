//! Measures one source file.

mod cognitive;
mod fingerprint;
mod functions;
mod imports;
mod language;
mod names;
mod proofs;
mod reach;
mod syntax;
mod words;

pub use functions::FunctionMetrics;
pub use imports::Import;
pub use language::Language;
pub use reach::Reach;
pub(crate) use syntax::first_line;
pub(crate) use words::{WordCounts, count_words};

use crate::paths::is_test;
use functions::measure_functions;
use proofs::without_proofs;
use serde::Serialize;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use tree_sitter::{Parser, Tree};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FileMetrics {
    pub path: String,
    pub language: Language,
    /// Lines that are not blank.
    pub lines: usize,
    /// The parser had to skip something, so results may be incomplete.
    pub syntax_errors: bool,
    pub functions: Vec<FunctionMetrics>,
    #[serde(skip)]
    pub imports: Vec<Import>,
    #[serde(skip)]
    pub(crate) words: WordCounts,
}

impl FileMetrics {
    /// Tests, and languages we cannot parse, do not count toward power.
    pub(crate) fn counts_toward_power(&self) -> bool {
        self.language != Language::Other && !is_test(&self.path)
    }
}

pub fn measure(path: String, language: Language, source: &[u8]) -> FileMetrics {
    let mut file = FileMetrics {
        path,
        language,
        lines: source
            .split(|b| *b == b'\n')
            .filter(|l| !l.trim_ascii().is_empty())
            .count(),
        syntax_errors: false,
        functions: Vec::new(),
        imports: Vec::new(),
        words: count_words(source),
    };
    if let Some(tree) = parse(language, source) {
        let root = tree.root_node();
        file.syntax_errors = root.has_error();
        file.functions = measure_functions(root, language, source);
        file.imports = imports::imports(root, language, source);
    }
    file
}

/// Only the functions, for reading history quickly.
pub(crate) fn functions_in(language: Language, source: &[u8]) -> Vec<FunctionMetrics> {
    parse(language, source).map_or_else(Vec::new, |tree| {
        measure_functions(tree.root_node(), language, source)
    })
}

thread_local! {
    static PARSERS: RefCell<HashMap<Language, Parser>> = RefCell::default();
}

pub(crate) fn parse(language: Language, source: &[u8]) -> Option<Tree> {
    let grammar = language.grammar()?;
    let source = match language {
        Language::Rattle => without_proofs(source),
        _ => Cow::Borrowed(source),
    };
    let tree = PARSERS.with_borrow_mut(|parsers| {
        parsers
            .entry(language)
            .or_insert_with(|| {
                let mut parser = Parser::new();
                parser
                    .set_language(&grammar)
                    .expect("grammar is compatible with this tree-sitter version");
                parser
            })
            .parse(&source, None)
            .expect("a language is set and parsing has no time limit")
    });
    Some(tree)
}
