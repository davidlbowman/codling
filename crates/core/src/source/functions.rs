use super::Language;
use super::cognitive::cognitive_cost;
use super::fingerprint::{fingerprint, token};
use super::names::{ANONYMOUS, function_name, scope_name, short_name};
use super::reach::{Reach, reach};
use super::syntax::{attributes, bytes, first_line, is_comment};
use super::words::count_mentions;
use serde::Serialize;
use tree_sitter::Node;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct FunctionMetrics {
    pub name: String,
    /// First line, counting from 1.
    pub line: usize,
    pub lines: usize,
    /// Lines with code on them. Comments, blank lines and docstrings do not
    /// count, nor do nested functions, which are measured on their own.
    pub own_lines: usize,
    /// Cyclomatic complexity: 1 plus every decision point.
    pub complexity: u32,
    /// How hard the control flow is to follow: branches cost more the deeper
    /// they are nested, and a run of the same operator counts once.
    pub cognitive: u32,
    /// Deepest level of nested control flow.
    pub nesting: u32,
    /// Hashes that near copies of this function share.
    #[serde(skip)]
    pub fingerprint: Vec<u64>,
    /// A test, or a helper only tests can see.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_test: bool,
    #[serde(skip)]
    pub reach: Reach,
    /// How often its own code mentions its name. Once unless it calls itself.
    #[serde(skip)]
    pub own_mentions: u32,
}

impl FunctionMetrics {
    /// The complexity that counts as debt. A plain `switch` has a path for every
    /// case but reads like a table, so the kinder of the two measures decides.
    pub fn tangle(&self) -> u32 {
        self.complexity.min(self.cognitive)
    }

    /// The name without its class.
    pub fn short_name(&self) -> &str {
        short_name(&self.name)
    }

    /// Nameless functions cannot be followed through history.
    pub fn is_anonymous(&self) -> bool {
        self.name.contains(ANONYMOUS)
    }

    pub fn last_line(&self) -> usize {
        self.line + self.lines - 1
    }
}

/// Measures every function in the tree, in the order they start.
///
/// This uses an explicit stack, because generated code can nest deeply enough to
/// overflow the real one.
pub(super) fn measure_functions(
    root: Node,
    language: Language,
    source: &[u8],
) -> Vec<FunctionMetrics> {
    let mut walk = FunctionWalk {
        language,
        source,
        ancestors: Vec::new(),
        contexts: Vec::new(),
        scopes: Vec::new(),
        drafts: Vec::new(),
    };
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        let context = walk.visit(node);
        if cursor.goto_first_child() {
            walk.ancestors.push(node);
            walk.contexts.push(context);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return walk.drafts.into_iter().map(Draft::finish).collect();
            }
            walk.ancestors.pop();
            walk.contexts.pop();
        }
    }
}

/// What a node inherits from the code around it.
#[derive(Clone, Copy, Default)]
struct NodeContext {
    /// Index of the draft it belongs to.
    function: Option<usize>,
    nesting: u32,
    /// Index of the class or similar it is in.
    scope: Option<usize>,
}

struct FunctionWalk<'a> {
    language: Language,
    source: &'a [u8],
    /// From the root down to the parent of the current node.
    ancestors: Vec<Node<'a>>,
    /// One for each ancestor.
    contexts: Vec<NodeContext>,
    scopes: Vec<String>,
    drafts: Vec<Draft>,
}

impl<'a> FunctionWalk<'a> {
    /// Returns what the node's children inherit.
    fn visit(&mut self, node: Node<'a>) -> NodeContext {
        let mut context = self.contexts.last().copied().unwrap_or_default();
        if self.language.is_function(node) {
            self.drafts.push(self.start_function(node, context.scope));
            context.function = Some(self.drafts.len() - 1);
            context.nesting = 0;
        } else if let Some(name) = scope_name(node, self.source) {
            self.scopes.push(name);
            context.scope = Some(self.scopes.len() - 1);
        }
        if let Some(function) = context.function {
            context.nesting = self.count(node, function, context.nesting);
        }
        context
    }

    fn start_function(&self, node: Node, scope: Option<usize>) -> Draft {
        let (language, source) = (self.language, self.source);
        let scope = scope.map(|i| self.scopes[i].as_str());
        let name = function_name(node, &self.ancestors, scope, language, source);
        let short = short_name(&name);
        let metrics = FunctionMetrics {
            line: first_line(node),
            lines: node.end_position().row - node.start_position().row + 1,
            complexity: 1,
            is_test: language.is_rust() && is_rust_test(node, &self.ancestors, source),
            reach: reach(node, short, &self.ancestors, language, source),
            own_mentions: count_mentions(bytes(node, source), short),
            name,
            ..FunctionMetrics::default()
        };
        Draft {
            metrics,
            tokens: Vec::new(),
            next_row: 0,
        }
    }

    /// Adds a node to its function, and returns the nesting inside the node.
    fn count(&mut self, node: Node, function: usize, nesting: u32) -> u32 {
        let draft = &mut self.drafts[function];
        if node.child_count() == 0 && !is_prose(node, &self.ancestors) {
            let parent = self.ancestors.last();
            let token = token(self.language, node, parent, self.source);
            draft.add_token(node, token);
        }
        let parent_kind = self.ancestors.last().map_or("", |p| p.kind());
        let metrics = &mut draft.metrics;
        metrics.cognitive += cognitive_cost(self.language, node, &self.ancestors, nesting);
        metrics.complexity += u32::from(self.language.is_decision(node.kind(), parent_kind));
        if !self.language.is_nesting(node.kind(), parent_kind) {
            return nesting;
        }
        metrics.nesting = metrics.nesting.max(nesting + 1);
        nesting + 1
    }
}

/// A function that is still being read.
struct Draft {
    metrics: FunctionMetrics,
    tokens: Vec<u64>,
    /// The first row not yet counted.
    next_row: usize,
}

impl Draft {
    fn add_token(&mut self, node: Node, token: u64) {
        self.tokens.push(token);
        // Tokens come in order, so a row is new if it is past the last.
        let first = node.start_position().row.max(self.next_row);
        let end = node.end_position().row + 1;
        self.metrics.own_lines += end.saturating_sub(first);
        self.next_row = self.next_row.max(end);
    }

    fn finish(self) -> FunctionMetrics {
        FunctionMetrics {
            fingerprint: fingerprint(&self.tokens),
            ..self.metrics
        }
    }
}

/// Rust keeps unit tests next to the code, under `#[cfg(test)]`.
fn is_rust_test(function: Node, ancestors: &[Node], source: &[u8]) -> bool {
    let modules = ancestors.iter().filter(|n| n.kind() == "mod_item");
    std::iter::once(&function)
        .chain(modules)
        .flat_map(|node| attributes(*node))
        .any(|attribute| {
            let attribute = String::from_utf8_lossy(bytes(attribute, source));
            attribute.contains("test") && !attribute.contains("not(test")
        })
}

/// Is this part of a comment or docstring?
fn is_prose(node: Node, ancestors: &[Node]) -> bool {
    let is_docstring = matches!(
        ancestors,
        [.., statement, string]
            if string.kind() == "string" && statement.kind() == "expression_statement"
    );
    is_docstring || is_comment(node) || ancestors.last().is_some_and(|p| is_comment(*p))
}
