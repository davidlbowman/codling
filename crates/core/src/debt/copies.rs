use crate::{FunctionMetrics, Scan, Spot};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// A hash found in more functions than this is boilerplate.
const MOST_HOLDERS: usize = 50;
/// How alike two functions must be, in percent.
const LEAST_SIMILARITY: usize = 75;
/// Copies with fewer lines than this are not worth sharing.
const FEWEST_LINES: usize = 10;
/// Two functions that only pass arguments on look alike, but sharing them would
/// hide more than it saves. A copy needs this complexity, or this many lines.
const LEAST_COMPLEXITY: u32 = 3;
const LONG_ANYWAY: usize = 30;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NearCopy {
    pub path: String,
    pub line: usize,
    pub name: String,
    /// In percent, ignoring local names, literals and formatting.
    pub similarity: usize,
}

/// Functions that are near copies of each other.
#[derive(Clone, Debug)]
pub struct CopyGroup<'a> {
    /// The longest one, which could do the work of all.
    pub first: Spot<'a>,
    pub others: Vec<Spot<'a>>,
}

impl<'a> CopyGroup<'a> {
    fn new(mut spots: Vec<Spot<'a>>) -> Self {
        // The sort is stable, so equal ones stay in path order.
        spots.sort_by_key(|s| Reverse(s.function.own_lines));
        Self {
            first: spots.remove(0),
            others: spots,
        }
    }

    pub fn spots(&self) -> impl Iterator<Item = &Spot<'a>> {
        std::iter::once(&self.first).chain(&self.others)
    }

    /// Lines that would go away if one copy did the work of all.
    pub fn extra_lines(&self) -> usize {
        self.others.iter().map(|s| s.function.own_lines).sum()
    }
}

/// Finds near copies without comparing every pair of functions.
pub struct CopyIndex<'a> {
    spots: Vec<Spot<'a>>,
    /// Hashes and the functions that have them, sorted. Much faster to build
    /// than a map when there are millions.
    by_hash: Vec<(u64, u32)>,
}

impl<'a> CopyIndex<'a> {
    pub fn new(scan: &'a Scan) -> Self {
        let spots: Vec<Spot> = scan
            .spots()
            .filter(|s| !s.function.fingerprint.is_empty())
            .collect();
        let mut by_hash: Vec<(u64, u32)> = spots
            .iter()
            .zip(0..)
            .flat_map(|(s, i)| s.function.fingerprint.iter().map(move |hash| (*hash, i)))
            .collect();
        by_hash.par_sort_unstable();
        Self { spots, by_hash }
    }

    /// Near copies of the function that starts at `line`, most alike first.
    pub fn copies_of(&self, path: &str, line: usize) -> Vec<NearCopy> {
        let mut spots = self.spots.iter();
        let Some(this) = spots.position(|s| s.path == path && s.function.line == line) else {
            return Vec::new();
        };
        let mut copies: Vec<NearCopy> = self
            .similar_to(this)
            .into_iter()
            .map(|(other, similarity)| {
                let Spot { path, function } = self.spots[other];
                NearCopy {
                    path: path.to_string(),
                    line: function.line,
                    name: function.name.clone(),
                    similarity,
                }
            })
            .collect();
        copies
            .sort_by(|a, b| (b.similarity, &a.path, a.line).cmp(&(a.similarity, &b.path, b.line)));
        copies
    }

    /// All functions with near copies, in groups. Most extra lines first.
    pub fn groups(&self) -> Vec<CopyGroup<'a>> {
        let is_worth_sharing = |i: &usize| is_worth_sharing(self.spots[*i].function);
        let pairs: Vec<(usize, usize)> = (0..self.spots.len())
            .into_par_iter()
            .filter(is_worth_sharing)
            .flat_map_iter(|i| {
                let others = self.similar_to(i).into_iter().map(|(other, _)| other);
                others
                    .filter(move |other| *other > i)
                    .filter(is_worth_sharing)
                    .map(move |other| (i, other))
            })
            .collect();

        let mut links = GroupLinks::new(self.spots.len());
        for (a, b) in &pairs {
            links.join(*a, *b);
        }
        let mut groups: BTreeMap<usize, Vec<Spot>> = BTreeMap::new();
        let members: BTreeSet<usize> = pairs.into_iter().flat_map(|(a, b)| [a, b]).collect();
        for i in members {
            groups
                .entry(links.first_of(i))
                .or_default()
                .push(self.spots[i]);
        }
        let mut groups: Vec<CopyGroup> = groups.into_values().map(CopyGroup::new).collect();
        groups.sort_by_key(|g| Reverse(g.extra_lines()));
        groups
    }

    /// Near copies by index, with how alike they are in percent.
    fn similar_to(&self, this: usize) -> Vec<(usize, usize)> {
        let fingerprint = &self.spots[this].function.fingerprint;
        let mut shared_hashes: FxHashMap<usize, usize> = FxHashMap::default();
        for hash in fingerprint {
            let start = self.by_hash.partition_point(|(h, _)| h < hash);
            let holders: Vec<usize> = self.by_hash[start..]
                .iter()
                .take(MOST_HOLDERS + 1)
                .take_while(|(h, _)| h == hash)
                .map(|(_, i)| *i as usize)
                .collect();
            if holders.len() <= MOST_HOLDERS {
                for other in holders.into_iter().filter(|o| *o != this) {
                    *shared_hashes.entry(other).or_default() += 1;
                }
            }
        }
        shared_hashes
            .into_iter()
            .map(|(other, shared)| {
                let other_size = self.spots[other].function.fingerprint.len();
                (other, 100 * shared / fingerprint.len().max(other_size))
            })
            .filter(|(_, similarity)| *similarity >= LEAST_SIMILARITY)
            .collect()
    }
}

fn is_worth_sharing(f: &FunctionMetrics) -> bool {
    f.own_lines >= FEWEST_LINES && (f.complexity >= LEAST_COMPLEXITY || f.own_lines >= LONG_ANYWAY)
}

/// A union-find: each function points toward the first member of its group.
struct GroupLinks(Vec<usize>);

impl GroupLinks {
    fn new(functions: usize) -> Self {
        Self((0..functions).collect())
    }

    fn first_of(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.first_of(a), self.first_of(b));
        self.0[a.max(b)] = a.min(b);
    }
}
