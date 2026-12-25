//! Finds code that does something in one particular way.

use crate::Language;
use crate::languages::RenamedImports;
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::ops::Range;
use std::rc::Rc;
use tree_sitter::{Node, Query, QueryCapture, QueryCursor, StreamingIterator};

/// The capture that marks the code a query is about.
const MARK: &str = "here";

/// Captures whose names start like this have to be the same text wherever they are,
/// also in the other queries of a pattern.
const SAME: &str = "same.";

/// Where one way of doing something is used.
#[derive(Debug)]
pub(super) struct Pattern {
    /// The query that finds places, as people wrote it.
    text: String,
    queries: BTreeMap<Language, Queries>,
    allowed_per_function: usize,
    include_tests: bool,
}

/// Queries only work with the language they were made for.
#[derive(Debug)]
struct Queries {
    found: Query,
    inside: Option<Query>,
    parts: Vec<Part>,
}

/// Something that has to be in captured code, or must not be.
#[derive(Debug)]
struct Part {
    /// The capture to look in.
    within: String,
    query: Query,
    is_wanted: bool,
}

/// A pattern as people write it.
pub(super) struct PatternSource<'a> {
    pub query: &'a str,
    pub inside: Option<&'a str>,
    /// By the capture they look in.
    pub contains: &'a BTreeMap<String, String>,
    pub unless: &'a BTreeMap<String, String>,
    pub allowed_per_function: usize,
    pub include_tests: bool,
}

impl Pattern {
    pub(super) fn new(source: &PatternSource, languages: &[Language]) -> io::Result<Self> {
        let mut queries = BTreeMap::new();
        for language in languages {
            queries.insert(*language, Queries::new(source, *language)?);
        }
        Ok(Self {
            text: source.query.to_string(),
            queries,
            allowed_per_function: source.allowed_per_function,
            include_tests: source.include_tests,
        })
    }

    /// Places that match. When some are allowed in each function, only the ones
    /// beyond that count.
    pub(super) fn find<'t>(&self, file: &File<'t, '_>) -> Vec<Match<'t>> {
        let queries = self.queries.get(&file.language);
        let found = queries.map(|q| file.matches(&q.found, file.root));
        self.check(file, found.unwrap_or_default())
    }

    /// The places among what the query found that count.
    fn check<'t, 'a>(
        &'a self,
        file: &File<'t, 'a>,
        found: Vec<Captured<'t, 'a>>,
    ) -> Vec<Match<'t>> {
        let language = file.language;
        let (Some(queries), Some(rules)) = (self.queries.get(&language), language.rules()) else {
            return Vec::new();
        };
        let mut found = queries.check(file, found);
        if !self.include_tests {
            found.retain(|m| !is_in_test(m.node, language, file.source));
        }
        let mut seen: FxHashMap<Option<usize>, usize> = FxHashMap::default();
        found.retain(|m| {
            let function = ancestors(m.node).find(|a| (rules.is_function)(*a));
            let count = seen.entry(function.map(|f| f.id())).or_default();
            *count += 1;
            *count > self.allowed_per_function
        });
        found
    }

    /// Does the query have a capture with this name?
    pub(super) fn has_capture(&self, name: &str) -> bool {
        let mut queries = self.queries.values();
        queries.all(|q| q.found.capture_index_for_name(name).is_some())
    }
}

impl Queries {
    fn new(source: &PatternSource, language: Language) -> io::Result<Self> {
        let marked = |text: &str| {
            let query = compile(language, text)?;
            match query.capture_index_for_name(MARK) {
                Some(_) => Ok(query),
                None => Err(io::Error::other(format!("the query has no @{MARK}"))),
            }
        };
        let found = marked(source.query)?;
        let inside = source.inside.map(marked).transpose()?;
        let wanted = source.contains.iter().map(|part| (part, true));
        let unwanted = source.unless.iter().map(|part| (part, false));
        let part = |((within, text), is_wanted): ((&String, &String), bool)| {
            let mut around = std::iter::once(&found).chain(&inside);
            if !around.any(|q| q.capture_index_for_name(within).is_some()) {
                let message = format!("nothing is captured as @{within}, so it cannot be searched");
                return Err(io::Error::other(message));
            }
            Ok(Part {
                within: within.clone(),
                query: compile(language, text)?,
                is_wanted,
            })
        };
        let parts = wanted
            .chain(unwanted)
            .map(part)
            .collect::<io::Result<_>>()?;
        Ok(Self {
            found,
            inside,
            parts,
        })
    }

    /// Code that all queries agree on, in source order and each node only once.
    fn check<'t, 'a>(
        &'a self,
        file: &File<'t, 'a>,
        mut found: Vec<Captured<'t, 'a>>,
    ) -> Vec<Match<'t>> {
        found.retain(|m| !m.marks.is_empty());
        if found.is_empty() {
            return Vec::new();
        }
        let inside = self.inside.as_ref();
        let inside = inside.map(|query| file.matches(query, file.root));
        let mut searched = Searched::default();
        let mut all = Vec::new();
        for one in found {
            for mark in &one.marks {
                let is_found = match &inside {
                    Some(inside) => inside.iter().any(|around| {
                        around.is_around(*mark)
                            && agree(&around.same, &one.same)
                            && self.has_right_parts(&[&one, around], file, &mut searched)
                    }),
                    None => self.has_right_parts(&[&one], file, &mut searched),
                };
                if is_found {
                    all.push(Match {
                        node: *mark,
                        captures: one.ranges_by_name(),
                    });
                }
            }
        }
        all.sort_by_key(|m| (m.node.start_byte(), m.node.end_byte(), m.node.id()));
        let mut seen = BTreeSet::new();
        all.retain(|m| seen.insert(m.node.id()));
        all
    }

    /// Is everything there that has to be, and nothing that must not be?
    fn has_right_parts<'a>(
        &'a self,
        captured: &[&Captured<'_, 'a>],
        file: &File<'_, 'a>,
        searched: &mut Searched<'a>,
    ) -> bool {
        let mut search = |index: usize| {
            let part: &'a Part = &self.parts[index];
            let within = part.within.as_str();
            let range = captured.iter().find_map(|c| c.ranges.get(within));
            let names = range.map(|range| {
                let found = searched.entry((index, range.clone()));
                let found = found.or_insert_with(|| file.names_within(&part.query, range));
                Rc::clone(found)
            });
            names.unwrap_or_default()
        };
        let known = captured.iter().flat_map(|c| &c.same);
        let known = known.map(|(name, text)| (*name, *text)).collect();
        self.agree_from(0, &known, &mut search)
    }

    /// Can this part and all later ones agree with the names known so far?
    fn agree_from<'a>(
        &self,
        index: usize,
        known: &Names<'a>,
        search: &mut impl FnMut(usize) -> Rc<FxHashSet<Names<'a>>>,
    ) -> bool {
        let Some(part) = self.parts.get(index) else {
            return true;
        };
        let found = search(index);
        let mut fitting = found.iter().filter(|names| agree(names, known));
        if !part.is_wanted {
            return fitting.next().is_none() && self.agree_from(index + 1, known, search);
        }
        fitting.any(|names| {
            let mut known = known.clone();
            known.extend(names);
            self.agree_from(index + 1, &known, search)
        })
    }
}

/// Many patterns that are looked for at once, because going through a file takes most
/// of the time.
pub(super) struct Together<'p> {
    patterns: Vec<&'p Pattern>,
    queries: FxHashMap<Language, Joined>,
}

/// The queries of all patterns for a language, as one.
struct Joined {
    query: Query,
    /// Which pattern each part of the query is from.
    owners: Vec<usize>,
}

impl<'p> Together<'p> {
    pub(super) fn new(patterns: Vec<&'p Pattern>) -> io::Result<Self> {
        let mut texts: BTreeMap<Language, (String, Vec<usize>)> = BTreeMap::new();
        for (index, pattern) in patterns.iter().enumerate() {
            for (language, queries) in &pattern.queries {
                let (text, owners) = texts.entry(*language).or_default();
                text.push_str(&pattern.text);
                text.push('\n');
                owners.extend(std::iter::repeat_n(index, queries.found.pattern_count()));
            }
        }
        let join = |(language, (text, owners)): (Language, (String, Vec<usize>))| {
            let query = compile(language, &text)?;
            Ok((language, Joined { query, owners }))
        };
        let queries: Vec<io::Result<_>> = texts.into_par_iter().map(join).collect();
        let queries = queries.into_iter().collect::<io::Result<_>>()?;
        Ok(Self { patterns, queries })
    }

    /// The places of every pattern, in the order they were given.
    pub(super) fn find<'t>(&self, file: &File<'t, '_>) -> Vec<Vec<Match<'t>>> {
        let mut found: Vec<Vec<Captured>> = Vec::new();
        found.resize_with(self.patterns.len(), Vec::new);
        if let Some(joined) = self.queries.get(&file.language) {
            file.search(&joined.query, file.root, |part, captured| {
                found[joined.owners[part]].push(captured);
            });
        }
        let patterns = self.patterns.iter().zip(found);
        patterns.map(|(p, found)| p.check(file, found)).collect()
    }
}

/// The names in each place that a part matched, by which part and where it looked.
type Searched<'a> = FxHashMap<(usize, Range<usize>), Rc<FxHashSet<Names<'a>>>>;

/// What the captures that have to be the same everywhere stand for.
type Names<'a> = BTreeMap<&'a str, &'a [u8]>;

fn agree(a: &Names, b: &Names) -> bool {
    let differs = |(name, text): (&&str, &&[u8])| b.get(name).is_some_and(|b| b != text);
    !a.iter().any(differs)
}

/// A file to search.
pub(super) struct File<'t, 's> {
    root: Node<'t>,
    language: Language,
    source: &'s [u8],
    /// What imports are really called, by their name in this file.
    renamed: RenamedImports<'s>,
}

/// What a query captured in one place.
struct Captured<'t, 'a> {
    marks: Vec<Node<'t>>,
    ranges: FxHashMap<&'a str, Range<usize>>,
    same: Names<'a>,
}

impl Captured<'_, '_> {
    fn ranges_by_name(&self) -> FxHashMap<String, Range<usize>> {
        let named = |(name, range): (&&str, &Range<usize>)| (name.to_string(), range.clone());
        self.ranges.iter().map(named).collect()
    }

    fn is_around(&self, node: Node) -> bool {
        self.marks.iter().any(|mark| {
            let (start, end) = (mark.start_byte(), mark.end_byte());
            start <= node.start_byte()
                && node.end_byte() <= end
                && ancestors(node).any(|a| a.id() == mark.id())
        })
    }
}

impl<'t, 's> File<'t, 's> {
    pub(super) fn new(root: Node<'t>, language: Language, source: &'s [u8]) -> Self {
        let renamed = language.rules().map(|r| (r.renamed_imports)(root, source));
        Self {
            root,
            language,
            source,
            renamed: renamed.unwrap_or_default(),
        }
    }

    fn names_within<'a>(&self, query: &'a Query, range: &Range<usize>) -> Rc<FxHashSet<Names<'a>>>
    where
        's: 'a,
    {
        let node = self.root.descendant_for_byte_range(range.start, range.end);
        let found = node.map(|node| self.matches(query, node));
        Rc::new(found.into_iter().flatten().map(|m| m.same).collect())
    }

    fn matches<'n, 'a>(&self, query: &'a Query, node: Node<'n>) -> Vec<Captured<'n, 'a>>
    where
        's: 'a,
    {
        let mut all = Vec::new();
        self.search(query, node, |_, captured| all.push(captured));
        all
    }

    /// Also says which part of the query it was.
    fn search<'n, 'a>(
        &self,
        query: &'a Query,
        node: Node<'n>,
        mut each: impl FnMut(usize, Captured<'n, 'a>),
    ) where
        's: 'a,
    {
        let text = |node: Node| {
            let text = &self.source[node.byte_range()];
            // Text in quotes can look the same, as in `import { v4 as uuid } from "uuid"`.
            let is_name = node.child_count() == 0 && node.kind().contains("identifier");
            let original = self.renamed.get(text).filter(|_| is_name);
            std::iter::once(*original.unwrap_or(&text))
        };
        let mut cursor = QueryCursor::new();
        let mut found = cursor.matches(query, node, text);
        while let Some(one) = found.next() {
            if let Some(captured) = self.captured(query, one.captures()) {
                each(one.pattern_index, captured);
            }
        }
    }

    /// Nothing if captures differ that have to be the same.
    fn captured<'n, 'a>(
        &self,
        query: &'a Query,
        captures: &[QueryCapture<'n>],
    ) -> Option<Captured<'n, 'a>>
    where
        's: 'a,
    {
        let mut all = Captured {
            marks: Vec::new(),
            ranges: FxHashMap::default(),
            same: Names::new(),
        };
        for capture in captures {
            let name = query.capture_names()[capture.index as usize];
            let (start, end) = (capture.node.start_byte(), capture.node.end_byte());
            if name == MARK {
                all.marks.push(capture.node);
            }
            if name.starts_with(SAME) {
                let text = &self.source[start..end];
                if *all.same.entry(name).or_insert(text) != text {
                    return None;
                }
            }
            // A capture that repeats covers everything from its first to its last.
            let range = all.ranges.entry(name).or_insert(start..end);
            *range = range.start.min(start)..range.end.max(end);
        }
        Some(all)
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
    pub captures: FxHashMap<String, Range<usize>>,
}

fn compile(language: Language, text: &str) -> io::Result<Query> {
    let name = format!("{language:?}").to_lowercase();
    let rules = language
        .rules()
        .ok_or_else(|| io::Error::other(format!("{name} cannot be parsed")))?;
    Query::new(&(rules.grammar)(), text)
        .map_err(|e| io::Error::other(format!("the query does not work for {name}: {e}")))
}

fn ancestors(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.parent(), Node::parent)
}
