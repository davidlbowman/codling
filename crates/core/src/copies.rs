use crate::{FunctionMetrics, Scan, is_test};
use serde::Serialize;
use std::collections::HashMap;

/// Tokens per hashed run.
const RUN: usize = 12;
/// One hash is kept from each window of this many runs.
const WINDOW: usize = 6;
/// Functions with fewer tokens are too small to call copies.
const SMALLEST: usize = 60;
/// A hash found in more functions than this is boilerplate.
const COMMON: usize = 50;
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
    kept
}

/// Finds near copies without comparing every pair of functions.
pub struct Copies<'a> {
    functions: Vec<(&'a str, &'a FunctionMetrics)>,
    by_hash: HashMap<u64, Vec<u32>>,
}

impl<'a> Copies<'a> {
    pub fn new(scan: &'a Scan) -> Self {
        let functions: Vec<_> = scan
            .files
            .iter()
            .filter(|f| !is_test(&f.path))
            .flat_map(|file| file.functions.iter().map(|f| (file.path.as_str(), f)))
            .filter(|(_, f)| !f.fingerprint.is_empty())
            .collect();
        let mut by_hash: HashMap<u64, Vec<u32>> = HashMap::new();
        for (i, (_, function)) in functions.iter().enumerate() {
            for hash in &function.fingerprint {
                by_hash.entry(*hash).or_default().push(i as u32);
            }
        }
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
        let mut shared: HashMap<u32, usize> = HashMap::new();
        for hash in &self.functions[this].1.fingerprint {
            let others = &self.by_hash[hash];
            if others.len() <= COMMON {
                for other in others.iter().filter(|o| **o as usize != this) {
                    *shared.entry(*other).or_default() += 1;
                }
            }
        }
        let size = self.functions[this].1.fingerprint.len();
        let mut copies: Vec<Copy> = shared
            .into_iter()
            .filter_map(|(other, shared)| {
                let (path, function) = self.functions[other as usize];
                let similarity = 100 * shared / size.max(function.fingerprint.len());
                (similarity >= ALIKE).then(|| Copy {
                    path: path.to_string(),
                    line: function.line,
                    name: function.name.clone(),
                    similarity,
                })
            })
            .collect();
        copies.sort_by(|a, b| {
            b.similarity
                .cmp(&a.similarity)
                .then_with(|| (&a.path, a.line).cmp(&(&b.path, b.line)))
        });
        copies
    }
}
