use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Go,
    JavaScript,
    Python,
    Rust,
    TypeScript,
    Tsx,
    /// Source code we recognize but cannot parse. Only its size is measured.
    Other,
}

impl Language {
    pub(crate) const PARSED_EXTENSIONS: [&str; 12] = [
        "go", "js", "jsx", "mjs", "cjs", "py", "pyi", "rs", "ts", "mts", "cts", "tsx",
    ];

    pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
        Some(match path.as_ref().extension()?.to_str()? {
            "go" => Self::Go,
            "js" | "jsx" | "mjs" | "cjs" => Self::JavaScript,
            "py" | "pyi" => Self::Python,
            "rs" => Self::Rust,
            "ts" | "mts" | "cts" => Self::TypeScript,
            "tsx" => Self::Tsx,
            "c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "cs" | "java" | "kt" | "kts"
            | "rb" | "php" | "swift" | "scala" | "dart" | "ex" | "exs" | "erl" | "hs" | "lua"
            | "ml" | "zig" | "sh" | "vue" | "svelte" | "s" | "S" | "pyx" | "pxd" => Self::Other,
            _ => return None,
        })
    }

    /// JavaScript, with or without types.
    pub(super) fn is_script(self) -> bool {
        matches!(self, Self::JavaScript | Self::TypeScript | Self::Tsx)
    }

    pub(crate) fn grammar(self) -> Option<tree_sitter::Language> {
        Some(match self {
            Self::Go => tree_sitter_go::LANGUAGE.into(),
            Self::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
            Self::Python => tree_sitter_python::LANGUAGE.into(),
            Self::Rust => tree_sitter_rust::LANGUAGE.into(),
            Self::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Self::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Self::Other => return None,
        })
    }

    /// Does this node start a function that is measured on its own?
    ///
    /// Closures, lambdas and one-expression arrow functions count toward the
    /// function that contains them.
    pub(crate) fn is_function(self, node: tree_sitter::Node) -> bool {
        match self {
            Self::Rust => node.kind() == "function_item",
            Self::Python => node.kind() == "function_definition",
            Self::Go => matches!(node.kind(), "function_declaration" | "method_declaration"),
            Self::JavaScript | Self::TypeScript | Self::Tsx => match node.kind() {
                "function_declaration"
                | "generator_function_declaration"
                | "function_expression"
                | "generator_function"
                | "method_definition" => true,
                "arrow_function" => node
                    .child_by_field_name("body")
                    .is_some_and(|b| b.kind() == "statement_block"),
                _ => false,
            },
            Self::Other => false,
        }
    }

    /// Does this node add a path through the function?
    pub(super) fn is_decision(self, kind: &str, parent: &str) -> bool {
        match self {
            Self::Rust => match kind {
                "if_expression" | "while_expression" | "for_expression" | "match_arm" => true,
                "&&" | "||" => matches!(parent, "binary_expression" | "let_chain"),
                _ => false,
            },
            Self::Python => match kind {
                "if_statement"
                | "elif_clause"
                | "for_statement"
                | "while_statement"
                | "except_clause"
                | "conditional_expression"
                | "case_clause"
                | "for_in_clause"
                | "if_clause" => true,
                "and" | "or" => parent == "boolean_operator",
                _ => false,
            },
            Self::Go => match kind {
                "if_statement" | "for_statement" | "expression_case" | "type_case"
                | "communication_case" => true,
                "&&" | "||" => parent == "binary_expression",
                _ => false,
            },
            Self::JavaScript | Self::TypeScript | Self::Tsx => match kind {
                "if_statement" | "for_statement" | "for_in_statement" | "while_statement"
                | "do_statement" | "switch_case" | "catch_clause" | "ternary_expression" => true,
                "&&" | "||" | "??" => parent == "binary_expression",
                _ => false,
            },
            Self::Other => false,
        }
    }

    /// Does this node put its contents one level deeper?
    ///
    /// `else if` continues a chain, so it stays at the level of the first `if`.
    pub(super) fn is_nesting(self, kind: &str, parent: &str) -> bool {
        match self {
            Self::Rust => match kind {
                "if_expression" => parent != "else_clause",
                "while_expression" | "for_expression" | "loop_expression" | "match_expression" => {
                    true
                }
                _ => false,
            },
            Self::Python => matches!(
                kind,
                "if_statement"
                    | "for_statement"
                    | "while_statement"
                    | "try_statement"
                    | "match_statement"
            ),
            Self::Go => match kind {
                "if_statement" => parent != "if_statement",
                "for_statement"
                | "expression_switch_statement"
                | "type_switch_statement"
                | "select_statement" => true,
                _ => false,
            },
            Self::JavaScript | Self::TypeScript | Self::Tsx => match kind {
                "if_statement" => parent != "else_clause",
                "for_statement" | "for_in_statement" | "while_statement" | "do_statement"
                | "switch_statement" | "try_statement" => true,
                _ => false,
            },
            Self::Other => false,
        }
    }
}
