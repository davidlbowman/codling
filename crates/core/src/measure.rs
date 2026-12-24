use crate::Language;
use crate::copies::fingerprint;
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;
use tree_sitter::{Node, Parser};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FileMetrics {
    pub path: String,
    pub language: Language,
    /// Lines that are not blank.
    pub lines: usize,
    /// The parser had to skip something, so results may be incomplete.
    pub syntax_errors: bool,
    pub functions: Vec<FunctionMetrics>,
}

/// What a node inherits from the code around it.
#[derive(Clone, Copy, Default)]
struct Context {
    function: Option<usize>,
    nesting: u32,
    scope: Option<usize>,
}

thread_local! {
    static PARSERS: RefCell<HashMap<Language, Parser>> = RefCell::default();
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
    };
    let Some(grammar) = language.grammar() else {
        return file;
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
            .parse(source, None)
            .expect("a language is set and parsing has no time limit")
    });
    file.syntax_errors = tree.root_node().has_error();
    file.functions = functions(tree.root_node(), language, source);
    file
}

/// Walks the tree with an explicit stack, because generated code can nest
/// deeply enough to overflow the real one.
fn functions(root: Node, language: Language, source: &[u8]) -> Vec<FunctionMetrics> {
    let mut found: Vec<FunctionMetrics> = Vec::new();
    let mut tokens: Vec<Vec<u64>> = Vec::new();
    // For each function, the first row not yet counted.
    let mut next_row: Vec<usize> = Vec::new();
    let mut scopes: Vec<String> = Vec::new();
    let mut ancestors: Vec<(Node, Context)> = Vec::new();
    let mut cursor = root.walk();

    loop {
        let node = cursor.node();
        let (parent, mut context) = match ancestors.last() {
            Some((parent, context)) => (Some(*parent), *context),
            None => (None, Context::default()),
        };
        let parent_kind = parent.map_or("", |p| p.kind());

        if language.is_function(node) {
            let scope = context.scope.map(|i| scopes[i].as_str());
            let lines = node.end_position().row - node.start_position().row + 1;
            tokens.push(Vec::new());
            next_row.push(0);
            found.push(FunctionMetrics {
                name: function_name(node, &ancestors, scope, language, source),
                line: node.start_position().row + 1,
                lines,
                own_lines: 0,
                complexity: 1,
                cognitive: 0,
                nesting: 0,
                fingerprint: Vec::new(),
            });
            context.function = Some(found.len() - 1);
            context.nesting = 0;
        } else if let Some(name) = scope_name(node, source) {
            scopes.push(name);
            context.scope = Some(scopes.len() - 1);
        }

        if let Some(function) = context.function {
            if node.child_count() == 0 && !is_prose(node, &ancestors) {
                tokens[function].push(token(node, source));
                // Tokens come in order, so a row is new if it is past the last.
                let first = node.start_position().row.max(next_row[function]);
                let end = node.end_position().row + 1;
                found[function].own_lines += end.saturating_sub(first);
                next_row[function] = next_row[function].max(end);
            }
            let function = &mut found[function];
            function.cognitive += cognitive(language, node, &ancestors, context.nesting);
            if language.is_decision(node.kind(), parent_kind) {
                function.complexity += 1;
            }
            if language.is_nesting(node.kind(), parent_kind) {
                context.nesting += 1;
                function.nesting = function.nesting.max(context.nesting);
            }
        }

        if cursor.goto_first_child() {
            ancestors.push((node, context));
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                for (function, tokens) in found.iter_mut().zip(&tokens) {
                    function.fingerprint = fingerprint(tokens);
                }
                return found;
            }
            ancestors.pop();
        }
    }
}

/// Is this part of a comment or docstring?
fn is_prose(node: Node, above: &[(Node, Context)]) -> bool {
    let mut parents = above.iter().rev().map(|(n, _)| n.kind());
    let (parent, grandparent) = (parents.next(), parents.next());
    node.kind().contains("comment")
        || parent.is_some_and(|p| p.contains("comment"))
        || (parent == Some("string") && grandparent == Some("expression_statement"))
}

/// What one node adds to cognitive complexity, after the model G. Ann Campbell
/// described for SonarSource in 2018. Recursion and labels are left out.
fn cognitive(language: Language, node: Node, above: &[(Node, Context)], nesting: u32) -> u32 {
    let parent = above.last().map(|(n, _)| *n);
    let parent_kind = parent.map_or("", |p| p.kind());
    match node.kind() {
        // Handling an error is a branch, but trying is not. The `try` around
        // this has already added a level.
        "catch_clause" | "except_clause" => nesting.max(1),
        "try_statement" => 0,
        "ternary_expression" | "conditional_expression" => 1 + nesting,
        "elif" => 1,
        "else" if matches!(parent_kind, "else_clause" | "if_statement") => 1,
        "&&" | "||" | "??" | "and" | "or" => {
            let outer = above.iter().rev().nth(1).map(|(n, _)| *n);
            let same = outer
                .filter(|o| parent.is_some_and(|p| p.kind() == o.kind()))
                .and_then(|o| o.child_by_field_name("operator"))
                .is_some_and(|o| o.kind() == node.kind());
            u32::from(language.is_decision(node.kind(), parent_kind) && !same)
        }
        kind if language.is_nesting(kind, parent_kind) => 1 + nesting,
        _ => 0,
    }
}

/// Local names and literals are reduced to their kind, so renaming a variable
/// does not hide a copy. Names of fields and types are kept, because code that
/// works on different things only looks alike.
fn token(node: Node, source: &[u8]) -> u64 {
    let kind = hash(node.kind().as_bytes());
    match node.kind() {
        "field_identifier" | "property_identifier" | "type_identifier" => {
            kind ^ hash(&source[node.byte_range()]).rotate_left(1)
        }
        _ => kind,
    }
}

/// FNV-1a. The standard hasher may change between Rust versions.
pub(crate) fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn text(node: Node, source: &[u8]) -> String {
    String::from_utf8_lossy(&source[node.byte_range()]).into_owned()
}

/// The class, impl or trait whose methods are named after it.
fn scope_name(node: Node, source: &[u8]) -> Option<String> {
    let field = match node.kind() {
        "impl_item" => "type",
        "trait_item"
        | "class_declaration"
        | "abstract_class_declaration"
        | "class"
        | "class_definition" => "name",
        _ => return None,
    };
    let name = node.child_by_field_name(field)?;
    // Drop generic arguments: `Foo<T>` is just `Foo`.
    let name = name.child_by_field_name("type").unwrap_or(name);
    Some(text(name, source))
}

fn function_name(
    node: Node,
    ancestors: &[(Node, Context)],
    scope: Option<&str>,
    language: Language,
    source: &[u8],
) -> String {
    let own = match node.child_by_field_name("name") {
        Some(name) => text(name, source),
        None => borrowed_name(ancestors, language, source),
    };
    let receiver = node
        .child_by_field_name("receiver")
        .and_then(|r| r.named_child(0))
        .and_then(|p| p.child_by_field_name("type"))
        .map(|t| text(t, source));
    let receiver = receiver
        .as_deref()
        .map(|r| r.trim_start_matches('*').split('[').next().unwrap_or(r));
    match receiver.or(scope) {
        Some(scope) => format!("{scope}.{own}"),
        None => own,
    }
}

/// Names an anonymous function after what it is assigned to, as in
/// `const load = wrap(() => { .. })`, or else after the call it is passed to.
fn borrowed_name(ancestors: &[(Node, Context)], language: Language, source: &[u8]) -> String {
    let mut callee = None;
    for (node, _) in ancestors.iter().rev() {
        let field = match node.kind() {
            "variable_declarator" | "public_field_definition" => "name",
            "field_definition" => "property",
            "pair" => "key",
            "assignment_expression" => "left",
            "call_expression" => {
                let function = node.child_by_field_name("function");
                callee = callee.or(function.map(|f| text(f, source)));
                continue;
            }
            "class_body" | "program" => break,
            _ if language.is_function(*node) => break,
            _ => continue,
        };
        if let Some(name) = node.child_by_field_name(field) {
            return text(name, source);
        }
    }
    match callee {
        Some(callee) if callee.len() <= 40 && !callee.contains(['\n', '(']) => {
            format!("{callee} callback")
        }
        _ => "<anonymous>".to_string(),
    }
}
