use crate::hash::hash;
use crate::languages::Import;
use crate::languages::rules::RenamedImports;
use crate::languages::syntax::{bytes, children, first_line, has_child, text};
use rustc_hash::{FxHashMap, FxHashSet};
use tree_sitter::Node;

/// TypeScript drops imports that are only used as types.
pub(super) fn imports(root: Node, has_types: bool, source: &[u8]) -> Vec<Import> {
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

/// `import { a as b } from "./x"`, unless it only imports types.
fn import_statement(
    node: Node,
    source: &[u8],
    used_values: Option<&FxHashSet<u64>>,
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

/// The names in `import { a as b } from "./x"`.
pub(super) fn renamed_imports<'s>(root: Node, source: &'s [u8]) -> RenamedImports<'s> {
    let mut renamed = FxHashMap::default();
    let mut left = children(root);
    left.retain(|node| node.kind() == "import_statement");
    while let Some(node) = left.pop() {
        if node.kind() != "import_specifier" {
            left.extend(children(node));
        } else if let (Some(name), Some(alias)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("alias"),
        ) {
            renamed.insert(bytes(alias, source), bytes(name, source));
        }
    }
    renamed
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
fn used_values(root: Node, source: &[u8]) -> FxHashSet<u64> {
    let mut used = FxHashSet::default();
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
