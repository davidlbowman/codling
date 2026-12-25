mod names;

use super::Reach;
use super::rules::{
    Import, ImportStyle, RenamedImports, Rules, as_written, grammar_says, never_a_test, no_field,
};
use super::syntax::{bytes, children, first_line, has_child, own_name, text};
use rustc_hash::FxHashMap;
use tree_sitter::Node;

pub(super) const RULES: Rules = Rules {
    extensions: &["py", "pyi"],
    manifests: &["pyproject.toml"],
    generated_names: &[],
    test_paths: &[],
    grammar: || tree_sitter_python::LANGUAGE.into(),
    before_parsing: as_written,
    is_function,
    decisions: &[
        "if_statement",
        "elif_clause",
        "for_statement",
        "while_statement",
        "except_clause",
        "conditional_expression",
        "case_clause",
        "for_in_clause",
        "if_clause",
    ],
    operators: &["and", "or"],
    operator_parents: &["boolean_operator"],
    nesting: &[
        "if_statement",
        "for_statement",
        "while_statement",
        "try_statement",
        "match_statement",
    ],
    nesting_unless_in: None,
    function_name: own_name,
    scope_field: |kind| (kind == "class_definition").then_some("name"),
    assigned_field: no_field,
    is_test: never_a_test,
    underscore_is_private: true,
    reach,
    is_shared_name: grammar_says,
    import_kinds: &[
        "import_statement",
        "import_from_statement",
        "future_import_statement",
    ],
    renamed_imports,
    library: &["python"],
    names: Some(names::NAMES),
    imports,
    import_style: ImportStyle::Module,
};

fn is_function(node: Node) -> bool {
    node.kind() == "function_definition"
}

fn reach(_: Node, name: &str, ancestors: &[Node], _: &[u8]) -> Reach {
    let is_decorated = ancestors
        .last()
        .is_some_and(|n| n.kind() == "decorated_definition");
    // A base class we cannot see may call any method.
    let is_derived = ancestors
        .iter()
        .any(|n| n.kind() == "class_definition" && has_child(*n, "argument_list"));
    if is_decorated || is_derived || name.starts_with("__") {
        return Reach::Hidden;
    }
    let is_local = ancestors.iter().any(|n| n.kind() == "function_definition");
    Reach::private_if(is_local || name.starts_with('_'))
}

fn imports(root: Node, source: &[u8]) -> Vec<Import> {
    let mut found = Vec::new();
    add_imports(root, source, &mut found);
    found
}

fn add_imports(node: Node, source: &[u8], found: &mut Vec<Import>) {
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
                add_imports(child, source, found);
            }
            _ => {}
        }
    }
}

/// `dt` stands for `datetime` after `from datetime import datetime as dt`.
fn renamed_imports<'s>(root: Node, source: &'s [u8]) -> RenamedImports<'s> {
    let mut renamed = FxHashMap::default();
    let mut left = children(root);
    while let Some(node) = left.pop() {
        match node.kind() {
            "import_statement"
            | "import_from_statement"
            | "if_statement"
            | "else_clause"
            | "try_statement"
            | "except_clause"
            | "block" => left.extend(children(node)),
            "aliased_import" => {
                let name = node.child_by_field_name("name");
                // `import a.b as c` has no single word for `c`.
                let name = name.filter(|name| name.named_child_count() == 1);
                if let (Some(name), Some(alias)) = (name, node.child_by_field_name("alias")) {
                    renamed.insert(bytes(alias, source), bytes(name, source));
                }
            }
            _ => {}
        }
    }
    renamed
}

fn is_for_type_checkers(if_statement: Node, source: &[u8]) -> bool {
    if_statement
        .child_by_field_name("condition")
        .is_some_and(|c| text(c, source).contains("TYPE_CHECKING"))
}
