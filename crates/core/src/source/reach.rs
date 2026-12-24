use super::Language;
use super::syntax::{attributes, children, has_child, text};
use tree_sitter::Node;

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

impl Reach {
    fn private_if(is_private: bool) -> Self {
        if is_private {
            Self::Private
        } else {
            Self::Public
        }
    }
}

pub(super) fn reach(
    node: Node,
    name: &str,
    ancestors: &[Node],
    language: Language,
    source: &[u8],
) -> Reach {
    // In most languages an underscore says that being unused is on purpose. In
    // Python it says private.
    let on_purpose = name.starts_with('_') && language != Language::Python;
    let nested_in_itself = ancestors
        .iter()
        .filter_map(|n| n.child_by_field_name("name"))
        .any(|n| text(n, source) == name);
    // `write!` calls `write_fmt` without naming it.
    let by_macro = name == "write_fmt";
    if name == "main" || on_purpose || nested_in_itself || by_macro {
        return Reach::Hidden;
    }
    match language {
        Language::CSharp => csharp_reach(node, ancestors, source),
        Language::Rust | Language::Rattle => rust_reach(node, ancestors, source),
        Language::Go if name == "init" => Reach::Hidden,
        Language::Go => Reach::private_if(name.starts_with(|c: char| !c.is_uppercase())),
        Language::Python => python_reach(name, ancestors),
        Language::JavaScript | Language::TypeScript | Language::Tsx => {
            script_reach(node, name, ancestors)
        }
        Language::Other => Reach::Hidden,
    }
}

/// Attributes that only make a promise about a function.
const PROMISES: [&str; 5] = [
    "#[never_panics]",
    "#[total]",
    "#[partial]",
    "#[inline]",
    "#[must_use]",
];

fn csharp_reach(node: Node, ancestors: &[Node], source: &[u8]) -> Reach {
    if node.kind() == "local_function_statement" {
        return Reach::Private;
    }
    let modifiers: Vec<&str> = children(node)
        .into_iter()
        .filter(|c| c.kind() == "modifier")
        .map(|c| text(c, source))
        .collect();
    let has = |wanted: &[&str]| modifiers.iter().any(|m| wanted.contains(m));
    // Attributes, interfaces, base classes and generators can all call it.
    let called_from_outside = node.kind() != "method_declaration"
        || has_child(node, "attribute_list")
        || has_child(node, "explicit_interface_specifier")
        || has(&["override", "extern", "partial"])
        || ancestors
            .iter()
            .any(|n| n.kind() == "interface_declaration");
    if called_from_outside {
        Reach::Hidden
    } else {
        Reach::private_if(!has(&["public", "internal", "protected"]))
    }
}

fn rust_reach(node: Node, ancestors: &[Node], source: &[u8]) -> Reach {
    let called_from_outside = ancestors.iter().any(|n| match n.kind() {
        "trait_item" | "foreign_mod_item" => true,
        "impl_item" => n.child_by_field_name("trait").is_some(),
        _ => false,
    });
    if called_from_outside || attributes(node).any(|a| !PROMISES.contains(&text(a, source))) {
        Reach::Hidden
    } else {
        Reach::private_if(!has_child(node, "visibility_modifier"))
    }
}

fn python_reach(name: &str, ancestors: &[Node]) -> Reach {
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

fn script_reach(node: Node, name: &str, ancestors: &[Node]) -> Reach {
    let above = |levels: usize| ancestors.iter().rev().nth(levels).map_or("", |n| n.kind());
    match node.kind() {
        "function_declaration" | "generator_function_declaration" => {
            Reach::private_if(above(0) != "export_statement")
        }
        "method_definition" if name.starts_with('#') => Reach::Private,
        // `const a = () => {}` sits in a declaration, which may be exported.
        _ if above(0) == "variable_declarator" => Reach::private_if(above(2) != "export_statement"),
        _ => Reach::Hidden,
    }
}
