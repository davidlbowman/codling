//! What changed in the debt between two versions.

use crate::{Assessment, DebtKind, Debts};
use rustc_hash::FxHashMap;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// Debt that is different between two versions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub kind: DebtKind,
    pub path: String,
    /// Empty for whole files.
    pub name: String,
    pub before: u64,
    pub after: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Comparison {
    pub power_before: u64,
    pub power_after: u64,
    pub debt_before: Debts,
    pub debt_after: Debts,
    /// Largest first.
    pub worse: Vec<Change>,
    /// Largest first.
    pub better: Vec<Change>,
}

impl Comparison {
    /// The largest improvement, unless it was undone elsewhere.
    pub fn best_hit(&self) -> Option<&Change> {
        let landed = self.debt_after.total() < self.debt_before.total();
        self.better.first().filter(|_| landed)
    }
}

pub fn compare(before: &Assessment, after: &Assessment) -> Comparison {
    let mut changes = without_moves(changes(before, after));
    changes.sort_by_key(|c| Reverse(c.before.abs_diff(c.after)));
    let (worse, better) = changes.into_iter().partition(|c| c.after > c.before);
    let (before, after) = (before.health(), after.health());
    Comparison {
        power_before: before.power(),
        power_after: after.power(),
        debt_before: before.debt,
        debt_after: after.debt,
        worse,
        better,
    }
}

fn changes(before: &Assessment, after: &Assessment) -> Vec<Change> {
    let (before, after) = (before.debt_by_key(), after.debt_by_key());
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    keys.into_iter()
        .map(|key| Change {
            kind: key.kind,
            path: key.path.clone(),
            name: key.name.clone(),
            before: before.get(key).copied().unwrap_or(0),
            after: after.get(key).copied().unwrap_or(0),
        })
        .filter(|c| c.before != c.after)
        .collect()
}

/// Moving a function to another file is neither better nor worse.
fn without_moves(changes: Vec<Change>) -> Vec<Change> {
    let mut gone: FxHashMap<(DebtKind, &str, u64), Vec<usize>> = FxHashMap::default();
    for (i, c) in changes.iter().enumerate().filter(|(_, c)| c.after == 0) {
        gone.entry((c.kind, &c.name, c.before)).or_default().push(i);
    }
    let mut moved = BTreeSet::new();
    for (i, c) in changes.iter().enumerate().filter(|(_, c)| c.before == 0) {
        let from = gone.get_mut(&(c.kind, c.name.as_str(), c.after));
        if let Some(from) = from.and_then(Vec::pop) {
            moved.extend([from, i]);
        }
    }
    let changes = changes.into_iter().enumerate();
    changes
        .filter(|(i, _)| !moved.contains(i))
        .map(|(_, change)| change)
        .collect()
}
