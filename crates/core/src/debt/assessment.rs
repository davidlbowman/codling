use super::unused::find_unused;
use super::{CopyGroup, CopyIndex, Cycle, DebtKind, Debts, Health, Limits, find_cycles};
use crate::paths::package_of;
use crate::{Scan, Spot};
use rustc_hash::FxHashSet;
use std::collections::BTreeMap;

/// Everything wrong with a scan.
#[derive(Debug)]
pub struct Assessment<'a> {
    pub limits: Limits,
    /// Lines that count toward power.
    pub lines: usize,
    pub tangled: Vec<Spot<'a>>,
    pub copied: Vec<CopyGroup<'a>>,
    pub circular: Vec<Cycle>,
    pub unused: Vec<Spot<'a>>,
}

/// Where debt is. The name is the function, and empty for cycles.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DebtKey {
    pub kind: DebtKind,
    pub path: String,
    pub name: String,
}

impl<'a> Assessment<'a> {
    pub fn new(scan: &'a Scan, limits: &Limits) -> Self {
        let mut assessment = Self {
            limits: *limits,
            lines: scan
                .files
                .iter()
                .filter(|f| f.counts_toward_power())
                .map(|f| f.lines)
                .sum(),
            tangled: Vec::new(),
            copied: CopyIndex::new(scan).groups(),
            circular: find_cycles(scan),
            unused: find_unused(scan),
        };
        // Unused functions should go, not be untangled.
        let unused = assessment.unused_places();
        assessment.tangled = scan
            .spots()
            .filter(|s| limits.tangled_debt(s.function) > 0)
            .filter(|s| !unused.contains(&(s.path, s.function.line)))
            .collect();
        assessment
    }

    /// Path and line of every unused function.
    pub(crate) fn unused_places(&self) -> FxHashSet<(&'a str, usize)> {
        let places = self.unused.iter().map(|s| (s.path, s.function.line));
        places.collect()
    }

    /// Debt by place, so two scans can be compared.
    pub fn debt_by_key(&self) -> BTreeMap<DebtKey, u64> {
        let mut by_key = BTreeMap::new();
        let mut add = |kind, path: &str, name: &str, debt| {
            let key = DebtKey {
                kind,
                path: path.to_string(),
                name: name.to_string(),
            };
            *by_key.entry(key).or_default() += debt;
        };
        for Spot { path, function } in &self.tangled {
            let debt = self.limits.tangled_debt(function);
            add(DebtKind::Tangled, path, &function.name, debt);
        }
        for Spot { path, function } in self.copied.iter().flat_map(|g| &g.others) {
            let debt = self.limits.needless_debt(function.own_lines);
            add(DebtKind::Copied, path, &function.name, debt);
        }
        for file in self.circular.iter().flat_map(|c| &c.files) {
            add(DebtKind::Circular, file, "", Cycle::DEBT_PER_FILE);
        }
        for Spot { path, function } in &self.unused {
            let debt = self.limits.needless_debt(function.own_lines);
            add(DebtKind::Unused, path, &function.name, debt);
        }
        by_key
    }

    pub fn health(&self) -> Health {
        let mut debt = Debts::default();
        for (key, amount) in self.debt_by_key() {
            debt += (key.kind, amount);
        }
        Health {
            lines: self.lines,
            debt,
        }
    }
}

/// The health of every package, by directory. The root is `.`.
pub fn health_by_package(scan: &Scan, assessment: &Assessment) -> BTreeMap<String, Health> {
    let packages: FxHashSet<&str> = scan.packages.iter().map(|p| p.path.as_str()).collect();
    let mut by_package: BTreeMap<String, Health> = BTreeMap::new();
    let mut health_of = |path: &str, change: &dyn Fn(&mut Health)| {
        let package = package_of(path, &packages).to_string();
        change(by_package.entry(package).or_default());
    };
    for file in scan.files.iter().filter(|f| f.counts_toward_power()) {
        health_of(&file.path, &|health| health.lines += file.lines);
    }
    for (key, debt) in assessment.debt_by_key() {
        health_of(&key.path, &|health| health.debt += (key.kind, debt));
    }
    by_package
}
