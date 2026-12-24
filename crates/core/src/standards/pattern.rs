//! Finds code that does something in one particular way.

use crate::Language;
use crate::languages::first_line;
use crate::settings::PathPatterns;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

/// The capture that marks the code a query is about.
const MARK: &str = "here";

/// Where one way of doing something is used.
#[derive(Debug)]
pub(super) struct Pattern {
    queries: HashMap<Language, Queries>,
    allowed_per_function: usize,
    except: PathPatterns,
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
        })
    }

    /// Lines that match. When some are allowed in each function, only the ones
    /// beyond that count.
    pub fn lines(&self, path: &str, root: Node, language: Language, source: &[u8]) -> Vec<usize> {
        let Some(queries) = self.queries.get(&language) else {
            return Vec::new();
        };
        if self.except.matches(path) {
            return Vec::new();
        }
        let is_function = |node| language.rules().is_some_and(|r| (r.is_function)(node));
        let mut found = marked(&queries.found, root, source);
        if let Some(inside) = &queries.inside {
            let around: HashSet<usize> = marked(inside, root, source)
                .iter()
                .map(|n| n.id())
                .collect();
            found.retain(|node| ancestors(*node).any(|a| around.contains(&a.id())));
        }
        let mut seen: HashMap<Option<usize>, usize> = HashMap::new();
        found.retain(|node| {
            let function = ancestors(*node).find(|a| is_function(*a));
            let count = seen.entry(function.map(|f| f.id())).or_default();
            *count += 1;
            *count > self.allowed_per_function
        });
        found.into_iter().map(first_line).collect()
    }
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

/// Nodes that a query marks, in source order and each only once.
fn marked<'t>(query: &Query, root: Node<'t>, source: &[u8]) -> Vec<Node<'t>> {
    let mark = query.capture_index_for_name(MARK);
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, root, source);
    let mut nodes = Vec::new();
    while let Some(found) = matches.next() {
        let captures = found.captures().iter();
        nodes.extend(captures.filter(|c| Some(c.index) == mark).map(|c| c.node));
    }
    nodes.sort_by_key(|n| (n.start_byte(), n.end_byte(), n.id()));
    let mut seen = BTreeSet::new();
    nodes.retain(|n| seen.insert(n.id()));
    nodes
}

fn ancestors(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.parent(), Node::parent)
}
