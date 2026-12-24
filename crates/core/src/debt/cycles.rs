use super::knots::find_knots;
use super::modules::ModuleIndex;
use crate::{Scan, is_test};
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};

/// A few starting points are enough to find a short way around, and huge knots
/// stay fast.
const MOST_STARTS: usize = 200;

/// Files that need each other to load, directly or through other files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cycle {
    /// The shortest way around. The last file imports the first.
    pub steps: Vec<CycleStep>,
    /// Every file in the knot, which may be more than one cycle.
    pub files: Vec<String>,
    /// Which step takes the fewest names, so is probably easiest to cut.
    pub weakest: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CycleStep {
    pub path: String,
    /// Line of the import that leads to the next step.
    pub line: usize,
    /// What it takes from the next step. Empty when it takes the whole module.
    pub names: Vec<String>,
}

impl Cycle {
    pub(crate) const DEBT_PER_FILE: u64 = 500;

    pub(crate) fn debt(&self) -> u64 {
        Self::DEBT_PER_FILE * self.files.len() as u64
    }

    /// The step after this one.
    pub(crate) fn step_after(&self, i: usize) -> &CycleStep {
        &self.steps[(i + 1) % self.steps.len()]
    }
}

/// Largest first.
pub fn find_cycles(scan: &Scan) -> Vec<Cycle> {
    let graph = ImportGraph::new(scan);
    let targets: Vec<Vec<usize>> = graph
        .imports
        .iter()
        .map(|imports| imports.keys().copied().collect())
        .collect();
    let mut cycles: Vec<Cycle> = find_knots(&targets)
        .iter()
        .map(|knot| graph.cycle(knot))
        .collect();
    cycles.sort_by(|a, b| (b.files.len(), &a.files).cmp(&(a.files.len(), &b.files)));
    cycles
}

/// Files are numbered by their place in the scan.
struct ImportGraph<'a> {
    scan: &'a Scan,
    /// For each file, the files it imports.
    imports: Vec<BTreeMap<usize, ImportEdge>>,
}

struct ImportEdge {
    line: usize,
    names: Vec<String>,
}

impl<'a> ImportGraph<'a> {
    fn new(scan: &'a Scan) -> Self {
        let modules = ModuleIndex::new(scan);
        let mut imports = Vec::with_capacity(scan.files.len());
        for (importer, file) in scan.files.iter().enumerate() {
            let mut edges: BTreeMap<usize, ImportEdge> = BTreeMap::new();
            for import in file.imports.iter().filter(|_| !is_test(&file.path)) {
                for (target, names) in modules.targets(file, import) {
                    if target != importer {
                        let edge = edges.entry(target).or_insert(ImportEdge {
                            line: import.line,
                            names: Vec::new(),
                        });
                        edge.names.extend(names);
                    }
                }
            }
            imports.push(edges);
        }
        Self { scan, imports }
    }

    fn cycle(&self, knot: &[usize]) -> Cycle {
        let members: FxHashSet<usize> = knot.iter().copied().collect();
        let shortest = knot
            .iter()
            .take(MOST_STARTS)
            .filter_map(|start| self.way_around(&members, *start))
            .min_by_key(Vec::len)
            .unwrap_or_default();
        let path = |file: usize| self.scan.files[file].path.clone();
        let steps: Vec<CycleStep> = shortest
            .iter()
            .zip(shortest.iter().cycle().skip(1))
            .map(|(file, next)| {
                let ImportEdge { line, names } = &self.imports[*file][next];
                CycleStep {
                    path: path(*file),
                    line: *line,
                    names: names.clone(),
                }
            })
            .collect();
        // Taking the whole module is the hardest to cut.
        let hold = |step: &CycleStep| match step.names.len() {
            0 => usize::MAX,
            names => names,
        };
        Cycle {
            weakest: (0..steps.len())
                .min_by_key(|i| hold(&steps[*i]))
                .unwrap_or(0),
            steps,
            files: knot.iter().map(|file| path(*file)).collect(),
        }
    }

    /// The shortest way from a file back to itself.
    fn way_around(&self, members: &FxHashSet<usize>, start: usize) -> Option<Vec<usize>> {
        let mut came_from: FxHashMap<usize, usize> = FxHashMap::default();
        let mut queue = VecDeque::from([start]);
        while let Some(file) = queue.pop_front() {
            for &target in self.imports[file].keys().filter(|t| members.contains(t)) {
                if target == start {
                    let before = |file: &usize| came_from.get(file).copied();
                    let mut way: Vec<usize> = std::iter::successors(Some(file), before).collect();
                    way.reverse();
                    return Some(way);
                }
                came_from.entry(target).or_insert_with(|| {
                    queue.push_back(target);
                    file
                });
            }
        }
        None
    }
}
