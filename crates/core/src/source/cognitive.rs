use super::Language;
use tree_sitter::Node;

/// What one node adds to cognitive complexity, after the model G. Ann Campbell
/// described for SonarSource in 2018. Recursion and labels are left out.
pub(super) fn cognitive_cost(
    language: Language,
    node: Node,
    ancestors: &[Node],
    nesting: u32,
) -> u32 {
    let parent_kind = ancestors.last().map_or("", |p| p.kind());
    match node.kind() {
        // Handling an error is a branch, but trying is not. The `try` around
        // this has already added a level.
        "catch_clause" | "except_clause" => nesting.max(1),
        "try_statement" => 0,
        "ternary_expression" | "conditional_expression" => 1 + nesting,
        "elif" => 1,
        "else" if matches!(parent_kind, "else_clause" | "if_statement") => 1,
        "&&" | "||" | "??" | "and" | "or" => {
            let counts = language.is_decision(node.kind(), parent_kind);
            u32::from(counts && !continues_operator(node, ancestors))
        }
        kind if language.is_nesting(kind, parent_kind) => 1 + nesting,
        _ => 0,
    }
}

/// Is this the second `&&` of `a && b && c`?
fn continues_operator(operator: Node, ancestors: &[Node]) -> bool {
    let [.., outer, parent] = ancestors else {
        return false;
    };
    outer.kind() == parent.kind()
        && outer
            .child_by_field_name("operator")
            .is_some_and(|o| o.kind() == operator.kind())
}
