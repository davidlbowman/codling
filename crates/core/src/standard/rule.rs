use crate::Language;
use crate::languages::first_line;
use crate::settings::PathPatterns;
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

/// The capture that marks the code a query is about.
const MARK: &str = "here";

/// A rule as people write it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RuleSource {
    pub name: String,
    /// Why it is a problem.
    why: String,
    /// What to do instead.
    fix: String,
    languages: Vec<Language>,
    /// A tree-sitter query. `@here` marks what breaks the rule.
    query: String,
    /// Another query. Only code within its `@here` can break the rule.
    #[serde(default)]
    inside: Option<String>,
    /// Allow this many in each function.
    #[serde(default)]
    allowed_per_function: usize,
    /// Only these paths, written as in `.gitignore`. All of them if empty.
    #[serde(default)]
    files: Vec<String>,
    /// Paths where it is fine.
    #[serde(default)]
    except: Vec<String>,
    /// Tests, demos and benchmarks are left out unless this is set.
    #[serde(default)]
    include_tests: bool,
}

/// One best practice.
#[derive(Debug)]
pub struct Rule {
    /// Its adapter and name, such as `react/many-states`.
    pub id: String,
    pub why: String,
    pub fix: String,
    queries: HashMap<Language, Queries>,
    allowed_per_function: usize,
    files: Option<PathPatterns>,
    except: PathPatterns,
    include_tests: bool,
}

/// Queries only work with the language they were made for.
#[derive(Debug)]
struct Queries {
    broken: Query,
    inside: Option<Query>,
}

impl Rule {
    pub(super) fn new(id: String, source: RuleSource) -> io::Result<Self> {
        let fail = |message: String| io::Error::other(format!("rule {id}: {message}"));
        if source.languages.is_empty() {
            return Err(fail("name at least one language".into()));
        }
        let mut queries = HashMap::new();
        for language in source.languages {
            let compile = |text: &str| compile(language, text).map_err(fail);
            let pair = Queries {
                broken: compile(&source.query)?,
                inside: source.inside.as_deref().map(compile).transpose()?,
            };
            queries.insert(language, pair);
        }
        let files = match source.files.as_slice() {
            [] => None,
            lines => Some(PathPatterns::new(lines)?),
        };
        Ok(Self {
            id,
            why: source.why,
            fix: source.fix,
            queries,
            allowed_per_function: source.allowed_per_function,
            files,
            except: PathPatterns::new(&source.except)?,
            include_tests: source.include_tests,
        })
    }

    pub(super) fn applies_to(&self, path: &str, language: Language, is_test: bool) -> bool {
        self.queries.contains_key(&language)
            && (self.include_tests || !is_test)
            && self.files.as_ref().is_none_or(|f| f.matches(path))
            && !self.except.matches(path)
    }

    /// Lines that break the rule. When some are allowed in each function, only
    /// the ones beyond that count.
    pub(super) fn broken_lines(&self, root: Node, language: Language, source: &[u8]) -> Vec<usize> {
        let queries = &self.queries[&language];
        let is_function = |node| language.rules().is_some_and(|r| (r.is_function)(node));
        let mut found = marked(&queries.broken, root, source);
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
