use std::collections::{HashMap, HashSet, VecDeque};

pub type Graph = HashMap<String, HashSet<String>>;

pub fn order(graph: &Graph) -> Vec<&str> {
    let mut left: HashMap<&str, usize> =
        graph.iter().map(|(name, needs)| (name.as_str(), needs.len())).collect();
    let mut ready: VecDeque<&str> =
        left.iter().filter(|(_, count)| **count == 0).map(|(name, _)| *name).collect(); //~
    let mut order = Vec::new();
    while let Some(next) = ready.pop_front() {
        order.push(next);
        for (name, needs) in graph { //~
            if needs.contains(next) {
                let count = left.entry(name).or_default();
                *count -= 1;
                if *count == 0 {
                    ready.push_back(name);
                }
            }
        }
    }
    order
}

pub fn shared(left: &HashSet<String>, right: &HashSet<String>) -> Vec<String> {
    left.intersection(right).cloned().collect() //~
}

pub fn overlap(left: &HashSet<String>, right: &HashSet<String>) -> usize {
    left.intersection(right).count()
}
