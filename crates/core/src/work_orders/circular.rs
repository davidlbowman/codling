use super::{Effort, NO_NEW_DEBT, OrderWriter, RelatedCode, TESTS_PASS, WorkOrder};
use super::{by_commit, cost};
use crate::{Cycle, DebtKind};

/// Cutting an import means reading about this much of each file.
const LINES_PER_STEP: usize = 20;

impl OrderWriter<'_> {
    pub(super) fn circular(&self, cycle: &Cycle) -> WorkOrder {
        let cut = &cycle.steps[cycle.weakest];
        let next = cycle.step_after(cycle.weakest);
        let takes = if cut.names.is_empty() {
            "the whole module".to_string()
        } else {
            cut.names.join(", ")
        };
        let touches = cycle.steps.iter().flat_map(|s| self.history.file(&s.path));
        WorkOrder {
            kind: DebtKind::Circular,
            path: cut.path.clone(),
            line: cut.line,
            name: format!("import of {}", next.path),
            why: why_cut(cycle),
            related: related_imports(cycle),
            effort: Effort::of(LINES_PER_STEP * cycle.steps.len()),
            test: self.tests.matching(&cut.path),
            coverage: None,
            plan: vec![
                format!("Start with {}, which takes the least: {takes}", cut.path),
                format!(
                    "Move what it needs out of {} into a file that imports neither",
                    next.path
                ),
                "Do not hide the import inside a function".into(),
                "Keep public imports working and add no features".into(),
            ],
            done: vec![
                TESTS_PASS.into(),
                format!("{} no longer imports {}", cut.path, next.path),
                NO_NEW_DEBT.into(),
            ],
            debt: cycle.debt(),
            // Small knots come undone. Big ones need many steps.
            cost: cost(0, &[], &by_commit(touches)) / cycle.files.len() as u64,
        }
    }
}

fn why_cut(cycle: &Cycle) -> Vec<String> {
    let mut why = vec![format!(
        "{} files import each other in a circle",
        cycle.steps.len()
    )];
    if cycle.files.len() > cycle.steps.len() {
        why.push(format!(
            "part of a knot of {} files that all need each other",
            cycle.files.len()
        ));
    }
    why
}

fn related_imports(cycle: &Cycle) -> Vec<RelatedCode> {
    let steps = cycle.steps.iter().enumerate();
    steps
        .map(|(i, step)| RelatedCode {
            path: step.path.clone(),
            line: step.line,
            what: format!("imports {}", cycle.step_after(i).path),
        })
        .collect()
}
