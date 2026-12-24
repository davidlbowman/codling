use crate::debt::{Group, Spot, spots};
use crate::{FunctionMetrics, Scan};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Tokens per hashed run.
const RUN: usize = 12;
/// One hash is kept from each window of this many runs.
const WINDOW: usize = 6;
/// Functions with fewer tokens are too small to call copies.
const SMALLEST: usize = 60;
/// Functions with fewer different hashes are too repetitive to compare.
const DISTINCT: usize = 8;
/// A hash found in more functions than this is boilerplate.
const COMMON: usize = 50;
/// Copies with fewer lines than this are not worth sharing.
const SHORTEST: usize = 10;
/// Two functions that only pass arguments on look alike, but sharing them would
/// hide more than it saves. A copy needs this complexity, or this many lines.
const LOGIC: u32 = 3;
const LONG: usize = 30;
/// How alike two functions must be, in percent.
const ALIKE: usize = 75;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Copy {
    pub path: String,
    pub line: usize,
    pub name: String,
    /// In percent, ignoring local names, literals and formatting.
    pub similarity: usize,
}

/// Picks a small set of hashes that near copies will mostly share. This is
/// winnowing, as described by Schleimer, Wilkerson and Aiken in 2003.
pub(crate) fn fingerprint(tokens: &[u64]) -> Vec<u64> {
    if tokens.len() < SMALLEST {
        return Vec::new();
    }
    let runs: Vec<u64> = tokens
        .windows(RUN)
        .map(|run| {
            run.iter().fold(0, |hash: u64, token| {
                (hash.rotate_left(5) ^ token).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            })
        })
        .collect();
    let mut kept: Vec<u64> = runs
        .windows(WINDOW)
        .filter_map(|w| w.iter().min().copied())
        .collect();
    kept.sort_unstable();
    kept.dedup();
    // The same line over and over looks like any other function that repeats it.
    if kept.len() < DISTINCT {
        kept.clear();
    }
    kept
}

/// Finds near copies without comparing every pair of functions.
pub struct Copies<'a> {
    functions: Vec<(&'a str, &'a FunctionMetrics)>,
    /// Hashes and the functions that have them, sorted. Much faster to build
    /// than a map when there are millions.
    by_hash: Vec<(u64, u32)>,
}

impl<'a> Copies<'a> {
    pub fn new(scan: &'a Scan) -> Self {
        let functions: Vec<_> = spots(scan)
            .filter(|s| !s.function.fingerprint.is_empty())
            .map(|s| (s.path, s.function))
            .collect();
        let mut by_hash: Vec<(u64, u32)> = functions
            .iter()
            .enumerate()
            .flat_map(|(i, (_, f))| f.fingerprint.iter().map(move |hash| (*hash, i as u32)))
            .collect();
        by_hash.par_sort_unstable();
        Self { functions, by_hash }
    }

    /// Near copies of the function that starts at `line`, most alike first.
    pub fn of(&self, path: &str, line: usize) -> Vec<Copy> {
        let Some(this) = self
            .functions
            .iter()
            .position(|(p, f)| *p == path && f.line == line)
        else {
            return Vec::new();
        };
        let mut copies: Vec<Copy> = self
            .similar(this)
            .into_iter()
            .map(|(other, similarity)| {
                let (path, function) = self.functions[other];
                Copy {
                    path: path.to_string(),
                    line: function.line,
                    name: function.name.clone(),
                    similarity,
                }
            })
            .collect();
        copies.sort_by(|a, b| {
            b.similarity
                .cmp(&a.similarity)
                .then_with(|| (&a.path, a.line).cmp(&(&b.path, b.line)))
        });
        copies
    }

    /// All functions with near copies, in groups. Most extra lines first.
    pub fn groups(&self) -> Vec<Group<'a>> {
        let worth_sharing = |i: &usize| {
            let f = self.functions[*i].1;
            f.own_lines >= SHORTEST && (f.complexity >= LOGIC || f.own_lines >= LONG)
        };
        let pairs: Vec<(usize, usize)> = (0..self.functions.len())
            .into_par_iter()
            .filter(worth_sharing)
            .flat_map_iter(|i| {
                let others = self.similar(i).into_iter().map(|(other, _)| other);
                others
                    .filter(move |o| *o > i)
                    .filter(worth_sharing)
                    .map(move |o| (i, o))
                    .collect::<Vec<_>>()
            })
            .collect();
        // Each function points toward the first member of its group.
        let mut first: Vec<usize> = (0..self.functions.len()).collect();
        fn find(first: &mut [usize], mut i: usize) -> usize {
            while first[i] != i {
                first[i] = first[first[i]];
                i = first[i];
            }
            i
        }
        for (a, b) in &pairs {
            let (a, b) = (find(&mut first, *a), find(&mut first, *b));
            first[a.max(b)] = a.min(b);
        }
        let mut groups: BTreeMap<usize, Vec<Spot>> = BTreeMap::new();
        let members: BTreeSet<usize> = pairs.into_iter().flat_map(|(a, b)| [a, b]).collect();
        for i in members {
            let (path, function) = self.functions[i];
            let group = groups.entry(find(&mut first, i)).or_default();
            group.push(Spot { path, function });
        }
        let mut groups: Vec<Group> = groups
            .into_values()
            .map(|mut spots| {
                // The sort is stable, so equal ones stay in path order.
                spots.sort_by_key(|s| std::cmp::Reverse(s.function.own_lines));
                Group { spots }
            })
            .collect();
        groups.sort_by_key(|g| std::cmp::Reverse(g.extra_lines()));
        groups
    }

    /// Near copies by index, with how alike they are in percent.
    fn similar(&self, this: usize) -> Vec<(usize, usize)> {
        let mut shared: HashMap<u32, usize> = HashMap::new();
        for hash in &self.functions[this].1.fingerprint {
            let start = self.by_hash.partition_point(|(h, _)| h < hash);
            let same = self.by_hash[start..].iter().take(COMMON + 1);
            let others: Vec<u32> = same
                .take_while(|(h, _)| h == hash)
                .map(|(_, i)| *i)
                .collect();
            if others.len() <= COMMON {
                for other in others.iter().filter(|o| **o as usize != this) {
                    *shared.entry(*other).or_default() += 1;
                }
            }
        }
        let size = self.functions[this].1.fingerprint.len();
        shared
            .into_iter()
            .map(|(other, shared)| {
                let other = other as usize;
                let larger = size.max(self.functions[other].1.fingerprint.len());
                (other, 100 * shared / larger)
            })
            .filter(|(_, similarity)| *similarity >= ALIKE)
            .collect()
    }
}
