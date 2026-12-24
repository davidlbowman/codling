//! Adds up all debt in a scan, of every kind, on one scale: 1000 is one whole
//! limit too much.

use crate::{Copies, Cycle, FunctionMetrics, Language, Limits, Reach, Scan, cycles, is_test};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::AddAssign;

/// Debt for each file caught in an import cycle.
const PER_CYCLE_FILE: u64 = 500;
/// How much debt per 1000 lines halves the power.
const HALF_POWER: u64 = 3000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A function that is hard to follow.
    Tangled,
    /// Functions that are near copies of each other.
    Copied,
    /// Files that import each other.
    Circular,
    /// A function nothing calls.
    Unused,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Tangled, Self::Copied, Self::Circular, Self::Unused];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tangled => "tangled",
            Self::Copied => "copied",
            Self::Circular => "circular",
            Self::Unused => "unused",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Debts {
    pub tangled: u64,
    pub copied: u64,
    pub circular: u64,
    pub unused: u64,
}

impl Debts {
    pub fn of(&self, kind: Kind) -> u64 {
        match kind {
            Kind::Tangled => self.tangled,
            Kind::Copied => self.copied,
            Kind::Circular => self.circular,
            Kind::Unused => self.unused,
        }
    }

    fn slot(&mut self, kind: Kind) -> &mut u64 {
        match kind {
            Kind::Tangled => &mut self.tangled,
            Kind::Copied => &mut self.copied,
            Kind::Circular => &mut self.circular,
            Kind::Unused => &mut self.unused,
        }
    }

    pub fn total(&self) -> u64 {
        Kind::ALL.iter().map(|k| self.of(*k)).sum()
    }
}

impl AddAssign for Debts {
    fn add_assign(&mut self, other: Self) {
        for kind in Kind::ALL {
            *self.slot(kind) += other.of(kind);
        }
    }
}

/// Health from 0 to 1000, where 1000 is no debt at all. It depends on debt per
/// line, so growing does not make a repo weaker by itself.
pub fn power(debts: &Debts, lines: usize) -> u64 {
    let density = debts.total() * 1000 / (lines as u64).max(1);
    1000 * HALF_POWER / (HALF_POWER + density)
}

/// One function, and the file it is in.
#[derive(Clone, Copy, Debug)]
pub struct Spot<'a> {
    pub path: &'a str,
    pub function: &'a FunctionMetrics,
}

/// Functions that are near copies, largest first.
#[derive(Clone, Debug)]
pub struct Group<'a> {
    pub spots: Vec<Spot<'a>>,
}

impl Group<'_> {
    /// Lines that would go away if one copy did the work of all.
    pub fn extra_lines(&self) -> usize {
        self.spots[1..].iter().map(|s| s.function.own_lines).sum()
    }
}

/// Everything wrong with a scan.
#[derive(Debug)]
pub struct Assessment<'a> {
    pub limits: Limits,
    /// Code lines, without tests and languages we cannot parse.
    pub lines: usize,
    pub tangled: Vec<Spot<'a>>,
    pub copied: Vec<Group<'a>>,
    pub circular: Vec<Cycle>,
    pub unused: Vec<Spot<'a>>,
}

/// Which debt: its kind, file and function. Cycles have no function.
pub type Key = (Kind, String, String);

impl<'a> Assessment<'a> {
    pub fn new(scan: &'a Scan, limits: &Limits) -> Self {
        let unused = unused(scan);
        let dead: HashSet<(&str, usize)> =
            unused.iter().map(|s| (s.path, s.function.line)).collect();
        let tangled = spots(scan)
            .filter(|s| limits.debt(s.function) > 0 && !dead.contains(&(s.path, s.function.line)))
            .collect();
        Self {
            limits: *limits,
            lines: scan
                .files
                .iter()
                .filter(|f| f.language != Language::Other && !is_test(&f.path))
                .map(|f| f.lines)
                .sum(),
            tangled,
            copied: Copies::new(scan).groups(),
            circular: cycles(scan),
            unused,
        }
    }

    /// Debt by function or file, so two scans can be compared.
    pub fn items(&self) -> BTreeMap<Key, u64> {
        let mut items = BTreeMap::new();
        let mut add = |kind, path: &str, name: &str, debt| {
            *items
                .entry((kind, path.to_string(), name.to_string()))
                .or_default() += debt;
        };
        let by_lines = |f: &FunctionMetrics| length_debt(f.own_lines, &self.limits);
        for s in &self.tangled {
            let debt = self.limits.debt(s.function);
            add(Kind::Tangled, s.path, &s.function.name, debt);
        }
        for s in self.copied.iter().flat_map(|g| &g.spots[1..]) {
            add(Kind::Copied, s.path, &s.function.name, by_lines(s.function));
        }
        for file in self.circular.iter().flat_map(|c| &c.files) {
            add(Kind::Circular, file, "", PER_CYCLE_FILE);
        }
        for s in &self.unused {
            add(Kind::Unused, s.path, &s.function.name, by_lines(s.function));
        }
        items
    }

    pub fn debts(&self) -> Debts {
        total(&self.items())
    }
}

/// Lines and debt of every package, by directory. The root is `.`.
pub fn by_package(scan: &Scan, found: &Assessment) -> BTreeMap<String, (usize, Debts)> {
    let known: HashSet<&str> = scan.packages.iter().map(|p| p.path.as_str()).collect();
    let owner = |path: &str| match crate::scan::owner(path, &known) {
        "" => ".".to_string(),
        package => package.to_string(),
    };
    let mut packages: BTreeMap<String, (usize, Debts)> = BTreeMap::new();
    for file in &scan.files {
        if file.language != Language::Other && !is_test(&file.path) {
            packages.entry(owner(&file.path)).or_default().0 += file.lines;
        }
    }
    for ((kind, path, _), debt) in found.items() {
        let (_, debts) = packages.entry(owner(&path)).or_default();
        *debts.slot(kind) += debt;
    }
    packages
}

pub fn total(items: &BTreeMap<Key, u64>) -> Debts {
    let mut debts = Debts::default();
    for ((kind, ..), debt) in items {
        *debts.slot(*kind) += debt;
    }
    debts
}

/// Debt for code that should not be there at all.
pub fn length_debt(lines: usize, limits: &Limits) -> u64 {
    1000 * lines as u64 / limits.lines.max(1) as u64
}

pub(crate) fn spots(scan: &Scan) -> impl Iterator<Item = Spot<'_>> {
    let files = scan.files.iter().filter(|f| !is_test(&f.path));
    files.flat_map(|file| {
        let functions = file.functions.iter().filter(|f| !f.is_test);
        functions.map(|function| Spot {
            path: &file.path,
            function,
        })
    })
}

/// Private functions whose name appears nowhere but in their own code. Any other
/// mention counts as use, even in a comment, so this misses some.
fn unused(scan: &Scan) -> Vec<Spot<'_>> {
    let could_be: Vec<Spot> = spots(scan)
        .filter(|s| s.function.reach == Reach::Private && is_plain_name(s.function.short_name()))
        .collect();
    // How often each name is mentioned by the functions that have it.
    let mut own: HashMap<u64, u64> = HashMap::new();
    let hash = |s: &Spot| crate::measure::hash(s.function.short_name().as_bytes());
    for spot in &could_be {
        *own.entry(hash(spot)).or_default() += u64::from(spot.function.own_mentions);
    }
    let mut everywhere: HashMap<u64, u64> = HashMap::new();
    // `"_get_current_%s" % period` calls `_get_current_year`.
    let starts: HashSet<u64> = could_be
        .iter()
        .flat_map(|s| name_starts(s.function.short_name()))
        .collect();
    let mut built: HashSet<u64> = HashSet::new();
    let files: Vec<&Vec<(u64, u32)>> = scan
        .files
        .iter()
        .map(|f| &f.words)
        .chain(&scan.generated_words)
        .collect();
    let matching: Vec<&(u64, u32)> = files
        .par_iter()
        .flat_map_iter(|words| words.iter())
        .filter(|(word, _)| own.contains_key(word) || starts.contains(word))
        .collect();
    for (word, count) in matching {
        if own.contains_key(word) {
            *everywhere.entry(*word).or_default() += u64::from(*count);
        }
        if starts.contains(word) {
            built.insert(*word);
        }
    }
    could_be
        .into_iter()
        .filter(|s| everywhere.get(&hash(s)) == own.get(&hash(s)))
        .filter(|s| !name_starts(s.function.short_name()).any(|start| built.contains(&start)))
        .collect()
}

/// Hashes of `_get_` and `_get_current_` for `_get_current_year`.
fn name_starts(name: &str) -> impl Iterator<Item = u64> {
    name.match_indices('_')
        .map(|(i, _)| &name[..=i])
        .filter(|start| start.len() > 3)
        .map(|start| crate::measure::hash(start.as_bytes()))
}

fn is_plain_name(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() > 1 && name != "_" && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
}
