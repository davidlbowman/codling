//! Finds code that does something in one particular way.

use crate::Language;
use crate::settings::PathPatterns;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::ops::Range;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

/// The capture that marks the code a query is about.
const MARK: &str = "here";

/// Where one way of doing something is used.
#[derive(Debug)]
pub(super) struct Pattern {
    queries: HashMap<Language, Queries>,
    allowed_per_function: usize,
    except: PathPatterns,
    include_tests: bool,
}

/// Queries only work with the language they were made for.
#[derive(Debug)]
struct Queries {
    found: Query,
    inside: Option<Query>,
}

/// A pattern as people write it.
pub(super) struct PatternSource<'a> {
    pub query: &'a str,
    pub inside: Option<&'a str>,
    pub allowed_per_function: usize,
    pub except: &'a [String],
    pub include_tests: bool,
}

impl Pattern {
    pub fn new(source: &PatternSource, languages: &[Language]) -> io::Result<Self> {
        let mut queries = HashMap::new();
        for language in languages {
            let compile = |text: &str| compile(*language, text).map_err(io::Error::other);
            let pair = Queries {
                found: compile(source.query)?,
                inside: source.inside.map(compile).transpose()?,
            };
            queries.insert(*language, pair);
        }
        Ok(Self {
            queries,
            allowed_per_function: source.allowed_per_function,
            except: PathPatterns::new(source.except)?,
            include_tests: source.include_tests,
        })
    }

    /// Places that match. When some are allowed in each function, only the ones
    /// beyond that count.
    pub fn find<'t>(
        &self,
        path: &str,
        root: Node<'t>,
        language: Language,
        source: &[u8],
    ) -> Vec<Match<'t>> {
        let Some(queries) = self.queries.get(&language) else {
            return Vec::new();
        };
        if self.except.matches(path) {
            return Vec::new();
        }
        let is_function = |node| language.rules().is_some_and(|r| (r.is_function)(node));
        let mut found = matches(&queries.found, root, source);
        if let Some(inside) = &queries.inside {
            let around: HashSet<usize> = matches(inside, root, source)
                .iter()
                .map(|m| m.node.id())
                .collect();
            found.retain(|m| ancestors(m.node).any(|a| around.contains(&a.id())));
        }
        if !self.include_tests {
            found.retain(|m| !is_in_test(m.node, language, source));
        }
        let mut seen: HashMap<Option<usize>, usize> = HashMap::new();
        found.retain(|m| {
            let function = ancestors(m.node).find(|a| is_function(*a));
            let count = seen.entry(function.map(|f| f.id())).or_default();
            *count += 1;
            *count > self.allowed_per_function
        });
        found
    }

    /// Does the query have a capture with this name?
    pub fn has_capture(&self, name: &str) -> bool {
        let mut queries = self.queries.values();
        queries.all(|q| q.found.capture_index_for_name(name).is_some())
    }
}

/// Tests can sit in the same file as the code.
fn is_in_test(node: Node, language: Language, source: &[u8]) -> bool {
    let Some(rules) = language.rules() else {
        return false;
    };
    let mut around = std::iter::once(node).chain(ancestors(node));
    around.any(|n| (rules.is_test)(n, &[], source))
}

/// Code that a query marks, and the parts of it that have a name.
pub(super) struct Match<'t> {
    pub node: Node<'t>,
    pub captures: HashMap<String, Range<usize>>,
}

fn compile(language: Language, text: &str) -> Result<Query, String> {
    let name = format!("{language:?}").to_lowercase();
    let rules = language
        .rules()
        .ok_or_else(|| format!("{name} cannot be parsed"))?;
    let query = Query::new(&(rules.grammar)(), text)
        .map_err(|e| format!("the query does not work for {name}: {e}"))?;
    if query.capture_index_for_name(MARK).is_none() {
        return Err(format!("the query has no @{MARK}"));
    }
    Ok(query)
}

/// What a query marks, in source order and each node only once.
fn matches<'t>(query: &Query, root: Node<'t>, source: &[u8]) -> Vec<Match<'t>> {
    let mut cursor = QueryCursor::new();
    let mut found = cursor.matches(query, root, source);
    let mut all = Vec::new();
    while let Some(one) = found.next() {
        let mut captures: HashMap<String, Range<usize>> = HashMap::new();
        for capture in one.captures() {
            let name = query.capture_names()[capture.index as usize].to_string();
            let (start, end) = (capture.node.start_byte(), capture.node.end_byte());
            // A capture that repeats covers everything from its first to its last.
            let range = captures.entry(name).or_insert(start..end);
            *range = range.start.min(start)..range.end.max(end);
        }
        let marked = one.captures().iter();
        let marked = marked.filter(|c| query.capture_names()[c.index as usize] == MARK);
        all.extend(marked.map(|c| Match {
            node: c.node,
            captures: captures.clone(),
        }));
    }
    all.sort_by_key(|m| (m.node.start_byte(), m.node.end_byte(), m.node.id()));
    let mut seen = BTreeSet::new();
    all.retain(|m| seen.insert(m.node.id()));
    all
}

fn ancestors(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.parent(), Node::parent)
}
