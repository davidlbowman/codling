//! What a file says about other files: the words it mentions, what it imports,
//! and who could be calling its functions.

use crate::Language;
use crate::measure::hash;
use std::collections::HashSet;
use tree_sitter::Node;

/// An import that runs when the file is loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    /// As written, such as `./cart` or `..shop.cart`.
    pub from: String,
    /// What it takes from there. Empty when it takes the whole module.
    pub names: Vec<String>,
    pub line: usize,
}

/// Who could be calling a function.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// Only this repo, by name.
    Private,
    /// Possibly other projects too.
    Public,
    /// Something we cannot see, such as a framework or a trait.
    #[default]
    Hidden,
}

/// Every word in the source and how often it appears, comments and strings
/// included, so that a function called by its name in a string counts as used.
pub(crate) fn words(source: &[u8]) -> Vec<(u64, u32)> {
    let mut hashes: Vec<u64> = source
        .split(|b| !is_word(*b))
        .filter(|w| w.first().is_some_and(|b| !b.is_ascii_digit()))
        .map(hash)
        .collect();
    hashes.sort_unstable();
    hashes
        .chunk_by(|a, b| a == b)
        .map(|same| (same[0], same.len() as u32))
        .collect()
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'$') || !byte.is_ascii()
}

/// How often `word` appears in this source.
pub(crate) fn mentions(source: &[u8], word: &str) -> u32 {
    source
        .split(|b| !is_word(*b))
        .filter(|w| *w == word.as_bytes())
        .count() as u32
}

fn text<'a>(node: Node, source: &'a [u8]) -> &'a str {
    std::str::from_utf8(&source[node.byte_range()]).unwrap_or("")
}

fn children<'a>(node: Node<'a>) -> Vec<Node<'a>> {
    node.children(&mut node.walk()).collect()
}

fn has(node: Node, kind: &str) -> bool {
    children(node).iter().any(|c| c.kind() == kind)
}

/// Imports at the top of the file. Go and Rust are left out, because Go forbids
/// import cycles and Rust modules in one crate are compiled together.
pub(crate) fn imports(root: Node, language: Language, source: &[u8]) -> Vec<Import> {
    match language {
        Language::Python => {
            let mut found = Vec::new();
            python_imports(root, source, &mut found);
            found
        }
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            let typed = language != Language::JavaScript;
            // TypeScript drops imports that are only used as types.
            let values = typed.then(|| used_values(root, source));
            children(root)
                .into_iter()
                .filter_map(|node| script_import(node, source, values.as_ref()))
                .collect()
        }
        _ => Vec::new(),
    }
}

fn python_imports(node: Node, source: &[u8], found: &mut Vec<Import>) {
    for child in children(node) {
        let line = child.start_position().row + 1;
        let name_of = |n: Node| {
            let name = n.child_by_field_name("name").unwrap_or(n);
            text(name, source).to_string()
        };
        match child.kind() {
            "import_statement" => {
                let mut cursor = child.walk();
                for module in child.children_by_field_name("name", &mut cursor) {
                    found.push(Import {
                        from: name_of(module),
                        names: Vec::new(),
                        line,
                    });
                }
            }
            "import_from_statement" => {
                let Some(module) = child.child_by_field_name("module_name") else {
                    continue;
                };
                let mut cursor = child.walk();
                let names = child.children_by_field_name("name", &mut cursor);
                found.push(Import {
                    from: text(module, source).to_string(),
                    names: names.map(name_of).collect(),
                    line,
                });
            }
            // These imports only exist for type checkers.
            "if_statement"
                if child
                    .child_by_field_name("condition")
                    .is_some_and(|c| text(c, source).contains("TYPE_CHECKING")) => {}
            "if_statement" | "else_clause" | "elif_clause" | "try_statement" | "except_clause"
            | "finally_clause" | "with_statement" | "block" => {
                python_imports(child, source, found);
            }
            _ => {}
        }
    }
}

fn script_import(node: Node, source: &[u8], values: Option<&HashSet<u64>>) -> Option<Import> {
    let line = node.start_position().row + 1;
    let unquote = |n: Node| text(n, source).trim_matches(['"', '\'', '`']).to_string();
    match node.kind() {
        "import_statement" | "export_statement" => {
            let from = unquote(node.child_by_field_name("source")?);
            if has(node, "type") {
                return None;
            }
            let mut names = Vec::new();
            let mut locals = Vec::new();
            specifiers(node, source, &mut names, &mut locals);
            let is_import = node.kind() == "import_statement";
            let erased = |values: &HashSet<u64>| {
                !locals.is_empty() && locals.iter().all(|l| !values.contains(l))
            };
            if is_import && has(node, "import_clause") && locals.is_empty()
                || is_import && values.is_some_and(erased)
            {
                return None;
            }
            Some(Import { from, names, line })
        }
        "lexical_declaration" | "variable_declaration" | "expression_statement" => {
            // `const x = require("./x")`, also with `.y` behind it
            let mut call = match node.kind() {
                "expression_statement" => node.named_child(0)?,
                _ => node.named_child(0)?.child_by_field_name("value")?,
            };
            while call.kind() == "member_expression" {
                call = call.child_by_field_name("object")?;
            }
            let function = call.child_by_field_name("function")?;
            let argument = call.child_by_field_name("arguments")?.named_child(0)?;
            (text(function, source) == "require" && argument.kind() == "string").then(|| Import {
                from: unquote(argument),
                names: Vec::new(),
                line,
            })
        }
        _ => None,
    }
}

/// Collects imported names, and hashes of what the file calls them.
fn specifiers(node: Node, source: &[u8], names: &mut Vec<String>, locals: &mut Vec<u64>) {
    for child in children(node) {
        match child.kind() {
            "import_clause" | "named_imports" | "export_clause" => {
                specifiers(child, source, names, locals);
            }
            "import_specifier" | "export_specifier" => {
                if has(child, "type") {
                    continue;
                }
                let Some(name) = child.child_by_field_name("name") else {
                    continue;
                };
                let local = child.child_by_field_name("alias").unwrap_or(name);
                names.push(text(name, source).to_string());
                locals.push(hash(text(local, source).as_bytes()));
            }
            "namespace_import" => {
                if let Some(local) = child.named_child(0) {
                    locals.push(hash(text(local, source).as_bytes()));
                }
            }
            "identifier" if node.kind() == "import_clause" => {
                names.push("default".to_string());
                locals.push(hash(text(child, source).as_bytes()));
            }
            _ => {}
        }
    }
}

/// Names used as values rather than types, outside imports.
fn used_values(root: Node, source: &[u8]) -> HashSet<u64> {
    let mut used = HashSet::new();
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        if matches!(node.kind(), "identifier" | "shorthand_property_identifier") {
            used.insert(hash(&source[node.byte_range()]));
        }
        if node.kind() != "import_statement" && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return used;
            }
        }
    }
}

/// `above` goes from the function's parent up to the root.
pub(crate) fn reach<'a>(
    node: Node<'a>,
    name: &str,
    above: impl Iterator<Item = Node<'a>> + Clone,
    language: Language,
    source: &[u8],
) -> Reach {
    // In most languages an underscore says that being unused is on purpose. In
    // Python it says private.
    let on_purpose = name.starts_with('_') && language != Language::Python;
    let nested_in_itself = above
        .clone()
        .filter_map(|n| n.child_by_field_name("name"))
        .any(|n| text(n, source) == name);
    // `write!` calls `write_fmt` without naming it.
    let by_macro = name == "write_fmt";
    if name == "main" || on_purpose || nested_in_itself || by_macro {
        return Reach::Hidden;
    }
    match language {
        Language::Rust => rust_reach(node, above),
        Language::Go if name == "init" => Reach::Hidden,
        Language::Go => private_if(name.starts_with(|c: char| !c.is_uppercase())),
        Language::Python => python_reach(name, above),
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            script_reach(node, name, above)
        }
        Language::Other => Reach::Hidden,
    }
}

fn private_if(is_private: bool) -> Reach {
    if is_private {
        Reach::Private
    } else {
        Reach::Public
    }
}

fn rust_reach<'a>(node: Node<'a>, mut above: impl Iterator<Item = Node<'a>>) -> Reach {
    let marked = std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling)
        .find(|n| !n.kind().contains("comment"))
        .is_some_and(|n| n.kind() == "attribute_item");
    let called_from_outside = above.any(|n| match n.kind() {
        "trait_item" | "foreign_mod_item" => true,
        "impl_item" => n.child_by_field_name("trait").is_some(),
        _ => false,
    });
    if marked || called_from_outside {
        Reach::Hidden
    } else {
        private_if(!has(node, "visibility_modifier"))
    }
}

fn python_reach<'a>(name: &str, above: impl Iterator<Item = Node<'a>>) -> Reach {
    let above: Vec<Node> = above.collect();
    let decorated = above
        .first()
        .is_some_and(|n| n.kind() == "decorated_definition");
    // A base class we cannot see may call any method.
    let derived = above
        .iter()
        .any(|n| n.kind() == "class_definition" && has(*n, "argument_list"));
    if decorated || derived || name.starts_with("__") {
        return Reach::Hidden;
    }
    let is_local = above.iter().any(|n| n.kind() == "function_definition");
    private_if(is_local || name.starts_with('_'))
}

fn script_reach<'a>(node: Node, name: &str, mut above: impl Iterator<Item = Node<'a>>) -> Reach {
    let parent = above.next().map_or("", |n| n.kind());
    match node.kind() {
        "function_declaration" | "generator_function_declaration" => {
            private_if(parent != "export_statement")
        }
        "method_definition" if name.starts_with('#') => Reach::Private,
        // `const a = () => {}` sits in a declaration, which may be exported.
        _ if parent == "variable_declarator" => {
            private_if(above.nth(1).map(|n| n.kind()) != Some("export_statement"))
        }
        _ => Reach::Hidden,
    }
}
