//! Reads which names a Python file binds, imports and uses.

use super::super::names::{Exports, Form, Layout, Name, NameRules, Outline, Scope};
use super::super::syntax::{first_line, text};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

pub(super) const NAMES: NameRules = NameRules {
    separator: ".",
    // Stubs only describe code.
    extensions: &["py"],
    outline,
    layout: Layout::Directories {
        own_file: "__init__",
    },
    relative,
    unexplained: |path, _| built_in(path),
    full_word: |word| built_in(&[word.to_string()]),
    same_as,
    form_mark: ("()", Form::Call),
    counts_doubt: false,
    is_ambiguous: true,
    import_line: None,
};

/// The list of names that `import *` takes.
const EXPORTS: &str = "__all__";

fn outline(root: Node, source: &[u8]) -> Outline {
    let mut reader = Reader {
        source,
        outline: Outline::default(),
        spaces: Vec::new(),
        exports: Vec::new(),
    };
    reader.open(None, false);
    reader.outline.scopes[0].module = Some(Vec::new());
    reader.visit_children(root, 0);
    reader.finish()
}

struct Reader<'s> {
    source: &'s [u8],
    outline: Outline,
    /// What is known about each scope while reading.
    spaces: Vec<Space>,
    /// Everything that the file does with `__all__`.
    exports: Vec<Exports>,
}

#[derive(Default)]
struct Space {
    bound: BTreeMap<String, Bound>,
    /// Names that belong to the file, or to a function around this one.
    global: BTreeSet<String>,
    nonlocal: BTreeSet<String>,
    /// Functions in a class do not see its names.
    is_class: bool,
}

/// What a name stands for in a scope.
#[derive(Clone, PartialEq, Eq)]
enum Bound {
    /// `None`, as in `except ImportError: json = None`, or not set yet.
    Nothing,
    Import(Vec<String>),
    Other,
}

impl Reader<'_> {
    fn open(&mut self, around: Option<usize>, is_class: bool) -> usize {
        let mut parent = around;
        while let Some(at) = parent.filter(|at| self.spaces[*at].is_class) {
            parent = self.outline.scopes[at].parent;
        }
        self.outline.scopes.push(Scope {
            parent,
            ..Scope::default()
        });
        self.spaces.push(Space {
            is_class,
            ..Space::default()
        });
        self.spaces.len() - 1
    }

    fn finish(mut self) -> Outline {
        for (space, scope) in self.spaces.into_iter().zip(&mut self.outline.scopes) {
            for (name, bound) in space.bound {
                match bound {
                    Bound::Import(path) => {
                        scope.imports.insert(name, path);
                    }
                    Bound::Nothing | Bound::Other => {
                        scope.items.insert(name);
                    }
                }
            }
        }
        self.outline.exports = match self.exports.len() {
            0 | 1 => self.exports.pop().unwrap_or_default(),
            _ => Exports::Unknown,
        };
        let Outline { scopes, names, .. } = &mut self.outline;
        // Only names that something here could explain are worth following.
        let imported: BTreeSet<&str> = scopes
            .iter()
            .flat_map(|s| s.imports.keys())
            .map(String::as_str)
            .collect();
        let has_globs = scopes.iter().any(|s| !s.globs.is_empty());
        names.retain(|name| {
            let first = name.path[0].as_str();
            name.import.is_some()
                || imported.contains(first)
                || has_globs && !first.starts_with('_')
                || BUILT_IN.binary_search(&first).is_ok()
        });
        self.outline
    }

    fn visit_children(&mut self, node: Node, scope: usize) {
        for child in children(node) {
            self.visit(child, scope);
        }
    }

    fn visit_field(&mut self, node: Node, field: &str, scope: usize) {
        if let Some(child) = node.child_by_field_name(field) {
            self.visit(child, scope);
        }
    }

    fn visit(&mut self, node: Node, scope: usize) {
        match node.kind() {
            "identifier" | "attribute" => self.add_name(node, scope, Form::Plain, None),
            "call" => {
                if let Some(function) = node.child_by_field_name("function") {
                    self.add_name(function, scope, Form::Call, None);
                }
                self.visit_field(node, "arguments", scope);
            }
            "subscript" => self.visit_subscript(node, scope, "__getitem__"),
            "comparison_operator" => self.visit_comparison(node, scope),
            "keyword_argument" => self.visit_field(node, "value", scope),
            "import_statement" => self.import_modules(node, scope),
            "import_from_statement" => self.import_names(node, scope),
            "future_import_statement" => {}
            "function_definition" | "class_definition" | "lambda" => {
                self.visit_definition(node, scope);
            }
            "list_comprehension"
            | "set_comprehension"
            | "dictionary_comprehension"
            | "generator_expression" => {
                let inner = self.open(Some(scope), false);
                self.visit_children(node, inner);
            }
            _ => self.visit_binding(node, scope),
        }
    }

    /// Statements that give something a name.
    fn visit_binding(&mut self, node: Node, scope: usize) {
        match node.kind() {
            "assignment" => self.visit_assignment(node, scope),
            "augmented_assignment" | "for_statement" | "for_in_clause" | "type_alias_statement" => {
                self.visit_with_target(node, "left", scope);
            }
            "except_clause" => self.visit_with_target(node, "alias", scope),
            "named_expression" => {
                if let Some(name) = node.child_by_field_name("name") {
                    self.bind(self.text(name), Bound::Other, scope);
                }
                self.visit_field(node, "value", scope);
            }
            "as_pattern_target" => self.bind_target(node, scope),
            "case_pattern" => self.bind_pattern(node, scope),
            "delete_statement" => self.visit_deleted(node, scope),
            "global_statement" | "nonlocal_statement" => self.share_names(node, scope),
            _ => self.visit_children(node, scope),
        }
    }

    /// The part in `field` gets its value from the rest.
    fn visit_with_target(&mut self, node: Node, field: &str, scope: usize) {
        let target = node.child_by_field_name(field);
        for child in children(node) {
            match Some(child) == target {
                true => self.bind_target(child, scope),
                false => self.visit(child, scope),
            }
        }
    }

    fn share_names(&mut self, node: Node, scope: usize) {
        let names = children(node).into_iter().map(|n| self.text(n));
        let names: Vec<String> = names.collect();
        let space = &mut self.spaces[scope];
        match node.kind() {
            "global_statement" => space.global.extend(names),
            _ => space.nonlocal.extend(names),
        }
    }

    fn visit_definition(&mut self, node: Node, scope: usize) {
        if let Some(name) = node.child_by_field_name("name") {
            self.bind(self.text(name), Bound::Other, scope);
        }
        let is_class = node.kind() == "class_definition";
        let inner = self.open(Some(scope), is_class);
        if let Some(parameters) = node.child_by_field_name("type_parameters") {
            self.bind_target(parameters, inner);
        }
        // What a class is built on, defaults and types are not part of the inside.
        for base in children_of(node, "superclasses") {
            match base.kind() {
                "identifier" | "attribute" => self.add_name(base, scope, Form::Call, None),
                _ => self.visit(base, scope),
            }
        }
        for parameter in children_of(node, "parameters") {
            self.visit_parameter(parameter, scope, inner);
        }
        self.visit_field(node, "return_type", scope);
        self.visit_field(node, "body", inner);
    }

    fn visit_parameter(&mut self, node: Node, around: usize, inner: usize) {
        for field in ["type", "value"] {
            self.visit_field(node, field, around);
        }
        match node.child_by_field_name("name") {
            Some(name) => self.bind_target(name, inner),
            None if node.kind() == "typed_parameter" => {
                if let Some(name) = node.named_child(0) {
                    self.bind_target(name, inner);
                }
            }
            None => self.bind_target(node, inner),
        }
    }

    fn visit_assignment(&mut self, node: Node, scope: usize) {
        let left = node.child_by_field_name("left");
        let right = node.child_by_field_name("right");
        self.visit_field(node, "type", scope);
        if let Some(right) = right {
            self.visit(right, scope);
        }
        let Some(left) = left else { return };
        let is_nothing = right.is_none_or(|right| right.kind() == "none");
        if left.kind() == "identifier" && self.text(left) == EXPORTS && scope == 0 {
            let exports = right.map(|right| self.exports_of(right));
            self.exports.extend(exports);
        } else if left.kind() == "identifier" && is_nothing {
            self.bind(self.text(left), Bound::Nothing, scope);
        } else {
            self.bind_target(left, scope);
        }
    }

    fn exports_of(&self, list: Node) -> Exports {
        let is_list = matches!(list.kind(), "list" | "tuple");
        let name = |node: Node| {
            let content = children(node)
                .into_iter()
                .find(|n| n.kind() == "string_content")?;
            (node.kind() == "string" && content.child_count() == 0).then(|| self.text(content))
        };
        let parts = children(list).into_iter().filter(|n| n.kind() != "comment");
        match parts.map(name).collect::<Option<BTreeSet<String>>>() {
            Some(names) if is_list => Exports::Only(names),
            _ => Exports::Unknown,
        }
    }

    /// `a[b]`, `a[b] = c` and `del a[b]` are calls of a method of `a`.
    fn visit_subscript(&mut self, node: Node, scope: usize, method: &str) {
        let value = node.child_by_field_name("value");
        for child in children(node) {
            match Some(child) == value {
                true => self.add_name(child, scope, Form::Plain, Some(method)),
                false => self.visit(child, scope),
            }
        }
    }

    /// `a in b` is a call of a method of `b`.
    fn visit_comparison(&mut self, node: Node, scope: usize) {
        let mut is_in = false;
        for child in node.children(&mut node.walk()) {
            if !child.is_named() {
                is_in = matches!(child.kind(), "in" | "not in");
            } else if is_in {
                self.add_name(child, scope, Form::Plain, Some("__contains__"));
            } else {
                self.visit(child, scope);
            }
        }
    }

    fn visit_deleted(&mut self, node: Node, scope: usize) {
        for child in children(node) {
            match child.kind() {
                "subscript" => self.visit_subscript(child, scope, "__delitem__"),
                "expression_list" => self.visit_deleted(child, scope),
                // `del a` only says that nobody needs the name anymore.
                "identifier" => {}
                _ => self.visit(child, scope),
            }
        }
    }

    fn bind_target(&mut self, node: Node, scope: usize) {
        match node.kind() {
            "identifier" => {
                let name = self.text(node);
                if name == EXPORTS {
                    self.exports.push(Exports::Unknown);
                }
                self.bind(name, Bound::Other, scope);
            }
            "subscript" => self.visit_subscript(node, scope, "__setitem__"),
            "attribute" => self.visit(node, scope),
            _ => {
                for child in children(node) {
                    self.bind_target(child, scope);
                }
            }
        }
    }

    /// `case Point(x=0, y=other)` compares with `Point`, and `other` is new.
    fn bind_pattern(&mut self, node: Node, scope: usize) {
        for child in children(node) {
            match child.kind() {
                "dotted_name"
                    if node.kind() == "class_pattern" || child.named_child_count() > 1 =>
                {
                    self.add_name(child, scope, Form::Plain, None);
                }
                "keyword_pattern" => {
                    // The first is what the class calls it.
                    for value in children(child).into_iter().skip(1) {
                        match value.kind() {
                            "dotted_name" => self.bind_target(value, scope),
                            _ => self.bind_pattern(value, scope),
                        }
                    }
                }
                "identifier" | "dotted_name" => self.bind_target(child, scope),
                _ => self.bind_pattern(child, scope),
            }
        }
    }

    fn bind(&mut self, name: String, bound: Bound, scope: usize) {
        let space = &self.spaces[scope];
        if space.nonlocal.contains(&name) {
            return;
        }
        let scope = if space.global.contains(&name) {
            0
        } else {
            scope
        };
        let old = self.spaces[scope].bound.entry(name);
        old.and_modify(|old| match (&*old, &bound) {
            (_, Bound::Nothing) => {}
            (Bound::Nothing, _) => old.clone_from(&bound),
            // Nobody can say which of them it is.
            (old_one, new) if old_one != new => *old = Bound::Other,
            _ => {}
        })
        .or_insert(bound);
    }

    /// `method` is what the code around it calls.
    fn add_name(&mut self, node: Node, scope: usize, form: Form, method: Option<&str>) {
        let mut path = match self.parts(node) {
            Ok(path) => path,
            Err(inner) => return self.visit(inner, scope),
        };
        if path[0] == EXPORTS && path.len() > 1 {
            // As in `__all__.extend(..)`.
            self.exports.push(Exports::Unknown);
        }
        path.extend(method.map(str::to_string));
        self.outline.names.push(Name {
            path,
            scope,
            line: first_line(node),
            range: node.byte_range(),
            form,
            in_test: false,
            is_glob: false,
            import: None,
        });
    }

    /// The parts of `a.b.c`, or what the code is that it starts with instead.
    fn parts<'t>(&self, node: Node<'t>) -> Result<Vec<String>, Node<'t>> {
        match node.kind() {
            "identifier" => Ok(vec![self.text(node)]),
            "dotted_name" => Ok(children(node).into_iter().map(|n| self.text(n)).collect()),
            "attribute" => {
                let fields = ["object", "attribute"].map(|field| node.child_by_field_name(field));
                let [Some(object), Some(attribute)] = fields else {
                    return Ok(vec![String::new()]);
                };
                let mut parts = self.parts(object)?;
                parts.push(self.text(attribute));
                Ok(parts)
            }
            _ => Err(node),
        }
    }

    /// `import a.b` gives the file `a`, and `import a.b as c` gives it `a.b`.
    fn import_modules(&mut self, node: Node, scope: usize) {
        for module in children(node) {
            let (path, alias) = self.imported(module);
            let Some(first) = path.first().cloned() else {
                continue;
            };
            let (name, bound) = match alias {
                Some(alias) => (alias, path.clone()),
                None => (first.clone(), vec![first]),
            };
            self.bind(name, Bound::Import(bound), scope);
            self.add_import(module, path, scope, false);
        }
    }

    fn import_names(&mut self, node: Node, scope: usize) {
        let Some(module) = node.child_by_field_name("module_name") else {
            return;
        };
        let from = self.module_path(module);
        for name in children(node).into_iter().filter(|n| *n != module) {
            if name.kind() == "wildcard_import" {
                self.outline.scopes[scope].globs.push(from.clone());
                self.add_import(name, from.clone(), scope, true);
                continue;
            }
            let (name_path, alias) = self.imported(name);
            let Some(alias) = alias.or_else(|| name_path.last().cloned()) else {
                continue;
            };
            let path = [from.as_slice(), &name_path].concat();
            self.bind(alias, Bound::Import(path.clone()), scope);
            self.add_import(name, path, scope, false);
        }
    }

    /// `..a.b` starts with a part for the dots.
    fn module_path(&self, module: Node) -> Vec<String> {
        if module.kind() != "relative_import" {
            return self.parts(module).unwrap_or_default();
        }
        let part = |node: Node| match node.kind() {
            "import_prefix" => {
                let dots = self.text(node).chars().filter(|c| *c == '.').count();
                vec![".".repeat(dots)]
            }
            _ => self.parts(node).unwrap_or_default(),
        };
        children(module).into_iter().flat_map(part).collect()
    }

    /// A path in an import, and what the file calls it if that is something else.
    fn imported(&self, node: Node) -> (Vec<String>, Option<String>) {
        let name = node.child_by_field_name("name");
        let alias = node.child_by_field_name("alias");
        let path = match name.unwrap_or(node) {
            path if path.kind() == "dotted_name" => self.parts(path).unwrap_or_default(),
            _ => Vec::new(),
        };
        (path, alias.map(|alias| self.text(alias)))
    }

    fn add_import(&mut self, node: Node, path: Vec<String>, scope: usize, is_glob: bool) {
        self.outline.names.push(Name {
            path,
            scope,
            line: first_line(node),
            range: node.byte_range(),
            form: Form::Plain,
            in_test: false,
            is_glob,
            import: Some(0..0),
        });
    }

    fn text(&self, node: Node) -> String {
        text(node, self.source).to_string()
    }
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.named_children(&mut node.walk()).collect()
}

fn children_of<'t>(node: Node<'t>, field: &str) -> Vec<Node<'t>> {
    let child = node.child_by_field_name(field);
    child.map(children).unwrap_or_default()
}

/// `.a` starts in the package that the file is in, and `..a` in the one around it.
fn relative(file: &str, module: &[String], path: &[String]) -> Option<Vec<String>> {
    let dots = path[0].len();
    if dots == 0 || !path[0].starts_with('.') {
        return None;
    }
    let is_package = file.ends_with("__init__.py");
    let ups = if is_package { dots - 1 } else { dots };
    // Above the codebase, nobody knows what there is.
    let start = module.len().checked_sub(ups).filter(|left| *left > 0);
    let start = start.map_or_else(|| vec![String::new(); 2], |left| module[..left].to_vec());
    Some([start.as_slice(), &path[1..]].concat())
}

fn built_in(path: &[String]) -> Option<Vec<String>> {
    BUILT_IN.binary_search(&path[0].as_str()).ok()?;
    let mut full = vec!["builtins".to_string()];
    full.extend(path.iter().cloned());
    Some(full)
}

/// `io.open` is the built-in one.
fn same_as(path: &mut [String]) {
    if path.len() > 1 && path[0] == "io" && path[1] == "open" {
        path[0] = "builtins".into();
    }
}

/// Names that need no import, in order.
const BUILT_IN: [&str; 143] = [
    "ArithmeticError",
    "AssertionError",
    "AttributeError",
    "BaseException",
    "BaseExceptionGroup",
    "BlockingIOError",
    "BrokenPipeError",
    "BufferError",
    "BytesWarning",
    "ChildProcessError",
    "ConnectionAbortedError",
    "ConnectionError",
    "ConnectionRefusedError",
    "ConnectionResetError",
    "DeprecationWarning",
    "EOFError",
    "EncodingWarning",
    "EnvironmentError",
    "Exception",
    "ExceptionGroup",
    "FileExistsError",
    "FileNotFoundError",
    "FloatingPointError",
    "FutureWarning",
    "GeneratorExit",
    "IOError",
    "ImportError",
    "ImportWarning",
    "IndentationError",
    "IndexError",
    "InterruptedError",
    "IsADirectoryError",
    "KeyError",
    "KeyboardInterrupt",
    "LookupError",
    "MemoryError",
    "ModuleNotFoundError",
    "NameError",
    "NotADirectoryError",
    "NotImplementedError",
    "OSError",
    "OverflowError",
    "PendingDeprecationWarning",
    "PermissionError",
    "ProcessLookupError",
    "PythonFinalizationError",
    "RecursionError",
    "ReferenceError",
    "ResourceWarning",
    "RuntimeError",
    "RuntimeWarning",
    "StopAsyncIteration",
    "StopIteration",
    "SyntaxError",
    "SyntaxWarning",
    "SystemError",
    "SystemExit",
    "TabError",
    "TimeoutError",
    "TypeError",
    "UnboundLocalError",
    "UnicodeDecodeError",
    "UnicodeEncodeError",
    "UnicodeError",
    "UnicodeTranslateError",
    "UnicodeWarning",
    "UserWarning",
    "ValueError",
    "Warning",
    "ZeroDivisionError",
    "__import__",
    "abs",
    "aiter",
    "all",
    "anext",
    "any",
    "ascii",
    "bin",
    "bool",
    "breakpoint",
    "bytearray",
    "bytes",
    "callable",
    "chr",
    "classmethod",
    "compile",
    "complex",
    "delattr",
    "dict",
    "dir",
    "divmod",
    "enumerate",
    "eval",
    "exec",
    "exit",
    "filter",
    "float",
    "format",
    "frozenset",
    "getattr",
    "globals",
    "hasattr",
    "hash",
    "help",
    "hex",
    "id",
    "input",
    "int",
    "isinstance",
    "issubclass",
    "iter",
    "len",
    "list",
    "locals",
    "map",
    "max",
    "memoryview",
    "min",
    "next",
    "object",
    "oct",
    "open",
    "ord",
    "pow",
    "print",
    "property",
    "quit",
    "range",
    "repr",
    "reversed",
    "round",
    "set",
    "setattr",
    "slice",
    "sorted",
    "staticmethod",
    "str",
    "sum",
    "super",
    "tuple",
    "type",
    "vars",
    "zip",
];
