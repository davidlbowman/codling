//! Reads which names a Rust file defines, imports and uses.

use super::super::names::{Form, Layout, Name, NameRules, Outline, Scope};
use super::super::syntax::{first_line, text};
use super::is_test;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::ops::Range;
use tree_sitter::Node;

pub(super) const NAMES: NameRules = NameRules {
    separator: "::",
    extensions: &["rs", "rt"],
    outline,
    layout: Layout::Packages {
        name: package,
        module,
    },
    relative,
    unexplained,
    full_word: |_| None,
    same_as,
    form_mark: ("!", Form::Macro),
    counts_doubt: true,
    is_ambiguous: false,
    import_line: Some(|path| format!("use {path};")),
};

fn outline(root: Node, source: &[u8]) -> Outline {
    let mut reader = Reader {
        source,
        outline: Outline::default(),
    };
    reader.open(root, None, Some(Vec::new()));
    reader.visit_children(root, 0, false);
    let Outline { scopes, names, .. } = &mut reader.outline;
    // A single word is only worth following if something here could explain it.
    let known: BTreeSet<&str> = scopes
        .iter()
        .flat_map(|s| s.items.iter().chain(s.imports.keys()))
        .map(String::as_str)
        .collect();
    let has_globs = scopes.iter().any(|s| !s.globs.is_empty());
    names.retain(|name| {
        name.path.len() > 1
            || has_globs
            || known.contains(name.path[0].as_str())
            || built_in(&name.path, name.form).is_some()
    });
    reader.outline
}

struct Reader<'s> {
    source: &'s [u8],
    outline: Outline,
}

/// A part of a `use`.
struct Leaf {
    path: Vec<String>,
    /// What it is called here. Missing if it imports everything.
    alias: Option<String>,
    range: Range<usize>,
}

impl Reader<'_> {
    fn open(&mut self, body: Node, parent: Option<usize>, module: Option<Vec<String>>) -> usize {
        let mut scope = Scope {
            parent,
            module,
            ..Scope::default()
        };
        for child in children(body) {
            match child.kind() {
                "use_declaration" => {
                    for leaf in self.leaves(child) {
                        match leaf.alias {
                            Some(alias) => {
                                scope.imports.insert(alias, leaf.path);
                            }
                            None => scope.globs.push(leaf.path),
                        }
                    }
                }
                "extern_crate_declaration" => {
                    let field = |name| child.child_by_field_name(name).map(|n| self.text(n));
                    if let (Some(name), Some(alias)) = (field("name"), field("alias")) {
                        scope.imports.insert(alias, vec![String::new(), name]);
                    }
                }
                kind if kind.ends_with("_item") || kind == "macro_definition" => {
                    if let Some(name) = child.child_by_field_name("name") {
                        scope.items.insert(self.text(name));
                    }
                }
                _ => {}
            }
        }
        self.outline.scopes.push(scope);
        self.outline.scopes.len() - 1
    }

    fn visit_children(&mut self, node: Node, scope: usize, in_test: bool) {
        for child in children(node) {
            self.visit(child, node, scope, in_test);
        }
    }

    /// Takes the parent, because a node has to search the whole tree for it.
    fn visit(&mut self, node: Node, parent: Node, scope: usize, in_test: bool) {
        let in_test = in_test || node.kind().ends_with("_item") && is_test(node, &[], self.source);
        match node.kind() {
            "use_declaration" => self.add_imports(node, scope, in_test),
            // `pub(crate)` names nothing.
            "visibility_modifier" => {}
            "mod_item" => {
                let name = node.child_by_field_name("name");
                if let (Some(name), Some(body)) = (name, node.child_by_field_name("body")) {
                    let mut module = self.module_of(scope);
                    module.push(self.text(name));
                    let inner = self.open(body, Some(scope), Some(module));
                    self.visit_children(body, inner, in_test);
                }
            }
            "enum_item" => {
                self.add_variants(node, scope);
                self.visit_children(node, scope, in_test);
            }
            "block" => {
                let is_scope = |n: &Node| {
                    n.kind() == "use_declaration"
                        || n.kind().ends_with("_item") && n.kind() != "attribute_item"
                };
                let inner = if children(node).iter().any(is_scope) {
                    self.open(node, Some(scope), None)
                } else {
                    scope
                };
                self.visit_children(node, inner, in_test);
            }
            "scoped_identifier" | "scoped_type_identifier" => {
                self.add_path(node, parent, scope, in_test);
            }
            "identifier" | "type_identifier" if !is_own_name(node, parent) => {
                let path = vec![self.text(node)];
                let form = form_of(is_macro_name(node, parent));
                self.add(path, node.byte_range(), node, form, scope, in_test);
            }
            "token_tree" | "token_tree_pattern" => self.add_tokens(node, scope, in_test),
            _ => self.visit_children(node, scope, in_test),
        }
    }

    fn module_of(&self, scope: usize) -> Vec<String> {
        let scopes = &self.outline.scopes;
        let around = std::iter::successors(Some(&scopes[scope]), |s| Some(&scopes[s.parent?]));
        let mut modules = around.filter_map(|s| s.module.clone());
        modules.next().unwrap_or_default()
    }

    /// An enum is like a module of its variants, also for `use Enum::*`.
    fn add_variants(&mut self, node: Node, scope: usize) {
        let (Some(name), Some(body)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("body"),
        ) else {
            return;
        };
        if self.outline.scopes[scope].module.is_none() {
            return;
        }
        let mut module = self.module_of(scope);
        module.push(self.text(name));
        let variants = children(body).into_iter();
        let names = variants.filter_map(|v| v.child_by_field_name("name"));
        let items = names.map(|n| self.text(n)).collect();
        self.outline.scopes.push(Scope {
            parent: Some(scope),
            module: Some(module),
            items,
            ..Scope::default()
        });
    }

    /// `a::b::<C>::d`, and the names in its `<..>`.
    fn add_path(&mut self, node: Node, parent: Node, scope: usize, in_test: bool) {
        let mut path = Vec::new();
        let is_whole = self.flatten(node, &mut path, scope, in_test);
        if is_whole {
            let form = form_of(is_macro_name(node, parent));
            self.add(path, node.byte_range(), node, form, scope, in_test);
        }
    }

    /// False if it starts with something that has no path, as in `<T as A>::b`.
    fn flatten(&mut self, node: Node, path: &mut Vec<String>, scope: usize, test: bool) -> bool {
        match node.kind() {
            "scoped_identifier" | "scoped_type_identifier" => {
                let is_whole = match node.child_by_field_name("path") {
                    Some(before) => self.flatten(before, path, scope, test),
                    None => {
                        path.push(String::new());
                        true
                    }
                };
                let name = node.child_by_field_name("name").map(|n| self.text(n));
                path.extend(name);
                is_whole
            }
            "generic_type" | "generic_type_with_turbofish" => {
                if let Some(arguments) = node.child_by_field_name("type_arguments") {
                    self.visit_children(arguments, scope, test);
                }
                let of = node.child_by_field_name("type");
                of.is_some_and(|of| self.flatten(of, path, scope, test))
            }
            "bracketed_type" => {
                self.visit_children(node, scope, test);
                false
            }
            _ => {
                path.push(self.text(node));
                true
            }
        }
    }

    /// The code given to a macro is only a list of words.
    fn add_tokens(&mut self, node: Node, scope: usize, in_test: bool) {
        let tokens = all_children(node);
        let mut at = 0;
        while at < tokens.len() {
            let token = tokens[at];
            if token.kind().starts_with("token_") {
                self.add_tokens(token, scope, in_test);
            }
            if !is_word(token) {
                at += 1;
                continue;
            }
            let mut end = at;
            let mut path = vec![self.text(token)];
            while end + 2 < tokens.len()
                && tokens[end + 1].kind() == "::"
                // As in `fastrand::u8(..)`, which is a function and not a type.
                && (is_word(tokens[end + 2]) || tokens[end + 2].kind() == "primitive_type")
            {
                end += 2;
                path.push(self.text(tokens[end]));
            }
            let is_member = at > 0 && tokens[at - 1].kind() == ".";
            if !is_member {
                let range = token.start_byte()..tokens[end].end_byte();
                let form = form_of(tokens.get(end + 1).is_some_and(|t| t.kind() == "!"));
                self.add(path, range, token, form, scope, in_test);
            }
            at = end + 1;
        }
    }

    fn add(
        &mut self,
        path: Vec<String>,
        range: Range<usize>,
        node: Node,
        form: Form,
        scope: usize,
        in_test: bool,
    ) {
        self.outline.names.push(Name {
            path,
            scope,
            line: first_line(node),
            range,
            form,
            in_test,
            is_glob: false,
            import: None,
        });
    }

    fn add_imports(&mut self, node: Node, scope: usize, in_test: bool) {
        let is_shared = children(node)
            .iter()
            .any(|n| n.kind() == "visibility_modifier");
        let is_whole = |leaf: &Leaf| {
            let argument = node.child_by_field_name("argument");
            argument.is_some_and(|a| a.byte_range() == leaf.range)
        };
        for leaf in self.leaves(node) {
            let import = match (is_shared, is_whole(&leaf)) {
                (true, _) => 0..0,
                (false, true) => node.byte_range(),
                (false, false) => leaf.range.clone(),
            };
            self.outline.names.push(Name {
                line: self.line_at(node, leaf.range.start),
                is_glob: leaf.alias.is_none(),
                path: leaf.path,
                scope,
                range: leaf.range,
                form: Form::Plain,
                in_test,
                import: Some(import),
            });
        }
    }

    fn line_at(&self, node: Node, byte: usize) -> usize {
        let before = &self.source[node.start_byte()..byte];
        first_line(node) + before.iter().filter(|b| **b == b'\n').count()
    }

    fn leaves(&self, declaration: Node) -> Vec<Leaf> {
        let mut leaves = Vec::new();
        if let Some(argument) = declaration.child_by_field_name("argument") {
            self.add_leaves(argument, &[], &mut leaves);
        }
        leaves
    }

    fn add_leaves(&self, node: Node, before: &[String], leaves: &mut Vec<Leaf>) {
        let join = |node: Option<Node>| {
            let mut path = before.to_vec();
            path.extend(node.into_iter().flat_map(|n| self.parts(n)));
            path
        };
        let mut push = |mut path: Vec<String>, alias: Option<String>| {
            // `a::{self}` is `a`.
            if path.len() > 1 && path.last().is_some_and(|p| p == "self") {
                path.pop();
            }
            leaves.push(Leaf {
                alias: alias.or_else(|| path.last().cloned()),
                path,
                range: node.byte_range(),
            });
        };
        match node.kind() {
            "use_list" => {
                for child in children(node) {
                    self.add_leaves(child, before, leaves);
                }
            }
            "scoped_use_list" => {
                let path = join(node.child_by_field_name("path"));
                if let Some(list) = node.child_by_field_name("list") {
                    self.add_leaves(list, &path, leaves);
                }
            }
            "use_as_clause" => {
                let alias = node.child_by_field_name("alias").map(|n| self.text(n));
                push(join(node.child_by_field_name("path")), alias);
            }
            "use_wildcard" => leaves.push(Leaf {
                path: join(children(node).first().copied()),
                alias: None,
                range: node.byte_range(),
            }),
            kind if kind.contains("comment") => {}
            _ => push(join(Some(node)), None),
        }
    }

    fn parts(&self, node: Node) -> Vec<String> {
        let mut parts = Vec::new();
        if node.kind() == "scoped_identifier" {
            match node.child_by_field_name("path") {
                Some(path) => parts = self.parts(path),
                None => parts.push(String::new()),
            }
            parts.extend(node.child_by_field_name("name").map(|n| self.text(n)));
        } else {
            parts.push(self.text(node));
        }
        parts
    }

    fn text(&self, node: Node) -> String {
        match text(node, self.source) {
            "$crate" => "crate".into(),
            // `r#type` is `type`.
            word => word.strip_prefix("r#").unwrap_or(word).into(),
        }
    }
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    node.named_children(&mut node.walk()).collect()
}

fn all_children(node: Node<'_>) -> Vec<Node<'_>> {
    node.children(&mut node.walk()).collect()
}

fn is_word(node: Node) -> bool {
    matches!(
        node.kind(),
        "identifier" | "type_identifier" | "self" | "super" | "crate" | "metavariable"
    )
}

/// The name of something that is defined here.
fn is_own_name(node: Node, parent: Node) -> bool {
    let is_definition = parent.kind().ends_with("_item") || parent.kind() == "macro_definition";
    is_definition && parent.child_by_field_name("name") == Some(node)
}

fn is_macro_name(node: Node, parent: Node) -> bool {
    parent.kind() == "macro_invocation" && parent.child_by_field_name("macro") == Some(node)
}

fn form_of(is_macro: bool) -> Form {
    if is_macro { Form::Macro } else { Form::Plain }
}

/// The full path of one that says where it starts.
fn relative(_: &str, module: &[String], path: &[String]) -> Option<Vec<String>> {
    let mut full = match path[0].as_str() {
        "crate" => module[..1].to_vec(),
        "self" | "super" => module.to_vec(),
        "" => Vec::new(),
        _ => return None,
    };
    let ups = path.iter().take_while(|p| *p == "super" || *p == "self");
    let ups: Vec<&String> = ups.collect();
    for _ in ups.iter().filter(|p| **p == "super") {
        full.pop();
    }
    let rest = &path[ups.len().max(1)..];
    full.extend(rest.iter().cloned());
    Some(full)
}

fn module(path: &str) -> Vec<String> {
    let path = path
        .strip_suffix(".rs")
        .or_else(|| path.strip_suffix(".rt"));
    let path = path.unwrap_or_default();
    let Some(inside) = path.strip_prefix("src/") else {
        // Tests, examples and the like are crates of their own.
        return vec![path.replace('/', ".")];
    };
    if inside.starts_with("bin/") {
        return vec![inside.replace('/', ".")];
    }
    let mut parts: Vec<String> = inside.split('/').map(str::to_string).collect();
    let is_root = parts.len() == 1 && matches!(parts[0].as_str(), "lib" | "main");
    if is_root || parts.last().is_some_and(|p| p == "mod") {
        parts.pop();
    }
    parts
}

fn package(manifest: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Manifest {
        package: Option<Named>,
        lib: Option<Named>,
    }
    #[derive(Deserialize)]
    struct Named {
        name: Option<String>,
    }
    let manifest: Manifest = toml::from_str(manifest).ok()?;
    let name = |named: Option<Named>| named.and_then(|n| n.name);
    let name = name(manifest.lib).or_else(|| name(manifest.package))?;
    Some(name.replace('-', "_"))
}

/// Everything else in the prelude is a trait that is used without naming it.
const PRELUDE: [(&str, &str); 22] = [
    ("Box", "boxed"),
    ("Clone", "clone"),
    ("Copy", "marker"),
    ("Default", "default"),
    ("Drop", "ops"),
    ("Eq", "cmp"),
    ("Err", "result::Result"),
    ("From", "convert"),
    ("Into", "convert"),
    ("Iterator", "iter"),
    ("None", "option::Option"),
    ("Ok", "result::Result"),
    ("Option", "option"),
    ("Ord", "cmp"),
    ("PartialEq", "cmp"),
    ("PartialOrd", "cmp"),
    ("Result", "result"),
    ("Some", "option::Option"),
    ("String", "string"),
    ("ToOwned", "borrow"),
    ("ToString", "string"),
    ("Vec", "vec"),
];

/// It can be built in, or start with a package.
fn unexplained(path: &[String], form: Form) -> Option<Vec<String>> {
    built_in(path, form).or_else(|| (path.len() > 1).then(|| path.to_vec()))
}

fn built_in(path: &[String], form: Form) -> Option<Vec<String>> {
    let mut full = vec!["std".to_string()];
    if form == Form::Macro {
        if path.len() > 1 {
            return None;
        }
    } else {
        let (_, module) = PRELUDE.iter().find(|(name, _)| *name == path[0])?;
        full.extend(module.split("::").map(str::to_string));
    }
    full.extend(path.iter().cloned());
    Some(full)
}

/// `core` and `alloc` are parts of `std`.
fn same_as(path: &mut [String]) {
    if matches!(path.first().map(String::as_str), Some("core" | "alloc")) {
        path[0] = "std".into();
    }
}
