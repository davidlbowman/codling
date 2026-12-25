use std::cmp::Reverse;
use std::collections::HashMap;

pub type Points = HashMap<String, u32>;

pub fn ranking(points: &Points) -> Vec<(String, u32)> {
    let mut all: Vec<_> = points.iter().map(|(name, score)| (name.clone(), *score)).collect(); //~
    all.sort_by_key(|(_, score)| Reverse(*score));
    all
}

pub fn stable_ranking(points: &Points) -> Vec<(String, u32)> {
    let mut all: Vec<_> = points.iter().map(|(name, score)| (name.clone(), *score)).collect();
    all.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    all
}

pub fn winner(points: &Points) -> Option<&String> {
    points.iter().max_by_key(|(_, score)| **score).map(|(name, _)| name) //~
}

pub fn best(points: &Points) -> u32 {
    points.values().copied().max().unwrap_or(0)
}
