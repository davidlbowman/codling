use super::{Effort, NO_NEW_DEBT, OrderWriter, RelatedCode, SAME_BEHAVIOR, TESTS_PASS, WorkOrder};
use super::{by_commit, cost};
use crate::{CopyGroup, DebtKind, Touch, count_fixes};

impl OrderWriter<'_> {
    pub(super) fn copied(&self, group: &CopyGroup) -> WorkOrder {
        let first = group.first;
        let debt = self.limits.needless_debt(group.extra_lines());
        let touches: Vec<&Touch> = group
            .spots()
            .flat_map(|s| self.history.function(s.path, &s.function.name))
            .collect();
        let commits = by_commit(touches.iter().copied());
        WorkOrder {
            kind: DebtKind::Copied,
            path: first.path.to_string(),
            line: first.function.line,
            name: first.function.name.clone(),
            why: self.why_share(group, &commits, touches.len() - commits.len()),
            related: group
                .others
                .iter()
                .map(|s| RelatedCode {
                    path: s.path.to_string(),
                    line: s.function.line,
                    what: s.function.name.clone(),
                })
                .collect(),
            effort: Effort::of(group.spots().map(|s| s.function.own_lines).sum()),
            test: self.tests.matching(first.path),
            coverage: self.coverage_of(first),
            plan: vec![
                "Compare the copies. If they only look alike by chance, leave them and say so"
                    .into(),
                "Make sure tests cover what each copy does differently".into(),
                "Move the shared part to one place, and pass in what differs".into(),
                SAME_BEHAVIOR.into(),
            ],
            done: vec![
                TESTS_PASS.into(),
                "The shared logic exists once".into(),
                NO_NEW_DEBT.into(),
            ],
            debt,
            cost: cost(debt, &commits, &[]),
        }
    }

    fn why_share(
        &self,
        group: &CopyGroup,
        commits: &[Touch],
        changed_together: usize,
    ) -> Vec<String> {
        let mut why = vec![
            format!(
                "{} near copies, {} lines more than one version needs",
                group.spots().count(),
                group.extra_lines()
            ),
            self.how_often_changed(commits.len(), count_fixes(commits)),
        ];
        if changed_together > 0 {
            why.push(format!(
                "{changed_together} times, copies had to be changed together"
            ));
        }
        why
    }
}
