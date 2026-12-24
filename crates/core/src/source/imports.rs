use super::Language;
use super::syntax::{bytes, children, first_line, has_child, text};
use crate::hash::hash;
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

/// Imports at the top of the file. Go and Rust are left out, because Go forbids
/// import cycles and Rust modules in one crate are compiled together.
pub(super) fn imports(root: Node, language: Language, source: &[u8]) -> Vec<Import> {
    if language == Language::Python {
        let mut found = Vec::new();
        python_imports(root, source, &mut found);
        return found;
    }
    if !language.is_script() {
        return Vec::new();
    }
    // TypeScript drops imports that are only used as types.
    let has_types = language != Language::JavaScript;
    let used_values = has_types.then(|| used_values(root, source));
    children(root)
        .into_iter()
        .filter_map(|node| match node.kind() {
            "import_statement" => import_statement(node, source, used_values.as_ref()),
            "export_statement" => Some(module_clause(node, source)?.import),
            _ => require_call(node, source),
        })
        .collect()
}

fn python_imports(node: Node, source: &[u8], found: &mut Vec<Import>) {
    let names = |statement: Node| -> Vec<String> {
        statement
            .children_by_field_name("name", &mut statement.walk())
            // `cart` for `cart as basket`
            .map(|n| text(n.child_by_field_name("name").unwrap_or(n), source).to_string())
            .collect()
    };
    for child in children(node) {
        let line = first_line(child);
        match child.kind() {
            "import_statement" => {
                found.extend(names(child).into_iter().map(|from| Import {
                    from,
                    names: Vec::new(),
                    line,
                }));
            }
            "import_from_statement" => {
                let module = child.child_by_field_name("module_name");
                found.extend(module.map(|module| Import {
                    from: text(module, source).to_string(),
                    names: names(child),
                    line,
                }));
            }
            "if_statement" if is_for_type_checkers(child, source) => {}
            "if_statement" | "else_clause" | "elif_clause" | "try_statement" | "except_clause"
            | "finally_clause" | "with_statement" | "block" => {
                python_imports(child, source, found);
            }
            _ => {}
        }
    }
}

fn is_for_type_checkers(if_statement: Node, source: &[u8]) -> bool {
    if_statement
        .child_by_field_name("condition")
        .is_some_and(|c| text(c, source).contains("TYPE_CHECKING"))
}

/// `import { a as b } from "./x"`, unless it only imports types.
fn import_statement(
    node: Node,
    source: &[u8],
    used_values: Option<&HashSet<u64>>,
) -> Option<Import> {
    let ModuleClause { import, locals } = module_clause(node, source)?;
    let only_types = if locals.is_empty() {
        // Without a clause, as in `import "./x"`, it runs for its effects.
        has_child(node, "import_clause")
    } else {
        used_values.is_some_and(|used| locals.iter().all(|l| !used.contains(l)))
    };
    (!only_types).then_some(import)
}

struct ModuleClause {
    import: Import,
    /// Hashes of what this file calls the names it takes.
    locals: Vec<u64>,
}

/// Reads an `import` or `export` that names another module.
fn module_clause(node: Node, source: &[u8]) -> Option<ModuleClause> {
    let from = unquote(node.child_by_field_name("source")?, source);
    if has_child(node, "type") {
        return None;
    }
    let mut clause = ModuleClause {
        import: Import {
            from,
            names: Vec::new(),
            line: first_line(node),
        },
        locals: Vec::new(),
    };
    clause.add_specifiers(node, source);
    Some(clause)
}

impl ModuleClause {
    fn add_specifiers(&mut self, node: Node, source: &[u8]) {
        for child in children(node) {
            match child.kind() {
                "import_clause" | "named_imports" | "export_clause" => {
                    self.add_specifiers(child, source);
                }
                "import_specifier" | "export_specifier" if !has_child(child, "type") => {
                    if let Some(name) = child.child_by_field_name("name") {
                        let local = child.child_by_field_name("alias").unwrap_or(name);
                        self.add(Some(text(name, source)), local, source);
                    }
                }
                "namespace_import" => {
                    if let Some(local) = child.named_child(0) {
                        self.add(None, local, source);
                    }
                }
                "identifier" if node.kind() == "import_clause" => {
                    self.add(Some("default"), child, source);
                }
                _ => {}
            }
        }
    }

    fn add(&mut self, name: Option<&str>, local: Node, source: &[u8]) {
        self.import.names.extend(name.map(str::to_string));
        self.locals.push(hash(bytes(local, source)));
    }
}

/// `const x = require("./x")`, also with `.y` behind it, or without `const x`.
fn require_call(node: Node, source: &[u8]) -> Option<Import> {
    let mut call = match node.kind() {
        "expression_statement" => node.named_child(0)?,
        "lexical_declaration" | "variable_declaration" => {
            node.named_child(0)?.child_by_field_name("value")?
        }
        _ => return None,
    };
    while call.kind() == "member_expression" {
        call = call.child_by_field_name("object")?;
    }
    let function = call.child_by_field_name("function")?;
    let argument = call.child_by_field_name("arguments")?.named_child(0)?;
    (text(function, source) == "require" && argument.kind() == "string").then(|| Import {
        from: unquote(argument, source),
        names: Vec::new(),
        line: first_line(node),
    })
}

fn unquote(node: Node, source: &[u8]) -> String {
    text(node, source)
        .trim_matches(['"', '\'', '`'])
        .to_string()
}

/// Names used as values rather than types, outside imports.
fn used_values(root: Node, source: &[u8]) -> HashSet<u64> {
    let mut used = HashSet::new();
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        if matches!(node.kind(), "identifier" | "shorthand_property_identifier") {
            used.insert(hash(bytes(node, source)));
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
