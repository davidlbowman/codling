use super::{Effort, NO_NEW_DEBT, OrderWriter, WorkOrder};
use crate::{DebtKind, Spot};

impl OrderWriter<'_> {
    pub(super) fn unused(&self, spot: &Spot) -> WorkOrder {
        let f = spot.function;
        let debt = self.limits.needless_debt(f.own_lines);
        WorkOrder {
            kind: DebtKind::Unused,
            path: spot.path.to_string(),
            line: f.line,
            name: f.name.clone(),
            why: vec![
                "nothing in this repo mentions its name".into(),
                format!("{} lines of code to read past", f.own_lines),
            ],
            related: Vec::new(),
            effort: Effort::S,
            test: self.tests.matching(spot.path),
            coverage: None,
            plan: vec![
                "Check that nothing calls it in a way a search would miss".into(),
                format!("Delete {}", f.name),
                "Delete anything that only it used".into(),
            ],
            done: vec![
                "The project builds and all tests pass".into(),
                format!("{} is gone", f.name),
                NO_NEW_DEBT.into(),
            ],
            debt,
            cost: debt,
        }
    }
}
