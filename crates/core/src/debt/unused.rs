use crate::hash::hash;
use crate::{Reach, Scan, Spot};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use rustc_hash::FxHashSet;

/// Private functions whose name appears nowhere but in their own code. Any other
/// mention counts as use, even in a comment, so this misses some.
pub(super) fn find_unused(scan: &Scan) -> Vec<Spot<'_>> {
    let candidates: Vec<Spot> = scan
        .spots()
        .filter(|s| s.function.reach == Reach::Private && is_plain_name(s.function.short_name()))
        .collect();
    let name_hash = |s: &Spot| hash(s.function.short_name().as_bytes());

    // How often each name is mentioned by the functions that have it.
    let mut own_mentions: FxHashMap<u64, u64> = FxHashMap::default();
    for spot in &candidates {
        *own_mentions.entry(name_hash(spot)).or_default() += u64::from(spot.function.own_mentions);
    }
    let prefixes: FxHashSet<u64> = candidates
        .iter()
        .flat_map(|s| prefix_hashes(s.function.short_name()))
        .collect();
    let all_mentions = count_in_repo(scan, |word| {
        own_mentions.contains_key(&word) || prefixes.contains(&word)
    });

    candidates
        .into_iter()
        .filter(|s| all_mentions.get(&name_hash(s)) == own_mentions.get(&name_hash(s)))
        .filter(|s| {
            let mut prefixes = prefix_hashes(s.function.short_name());
            !prefixes.any(|p| all_mentions.contains_key(&p))
        })
        .collect()
}

/// How often each wanted word appears in the whole repo, by hash.
fn count_in_repo(scan: &Scan, is_wanted: impl Fn(u64) -> bool + Sync) -> FxHashMap<u64, u64> {
    let files: Vec<_> = scan
        .files
        .iter()
        .map(|f| &f.words)
        .chain(&scan.generated_words)
        .collect();
    let found: Vec<&(u64, u32)> = files
        .par_iter()
        .flat_map_iter(|words| words.iter())
        .filter(|(word, _)| is_wanted(*word))
        .collect();
    let mut counts = FxHashMap::default();
    for (word, count) in found {
        *counts.entry(*word).or_default() += u64::from(*count);
    }
    counts
}

/// Hashes of `_get_` and `_get_current_` for `_get_current_year`, because
/// `"_get_current_%s" % period` can call it.
fn prefix_hashes(name: &str) -> impl Iterator<Item = u64> {
    name.match_indices('_')
        .map(|(i, _)| &name[..=i])
        .filter(|prefix| prefix.len() > 3)
        .map(|prefix| hash(prefix.as_bytes()))
}

fn is_plain_name(name: &str) -> bool {
    let mut chars = name.chars();
    name.len() > 1 && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
}
