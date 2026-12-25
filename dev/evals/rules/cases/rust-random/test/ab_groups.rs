use std::collections::HashMap;
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher, RandomState};

pub struct Experiment {
    pub name: String,
    pub share: u64,
    assigned: HashMap<u64, bool, RandomState>,
}

impl Experiment {
    pub fn new(name: &str, share: u64) -> Self {
        Self { name: name.to_owned(), share, assigned: HashMap::new() }
    }

    pub fn includes(&mut self, user: u64) -> bool {
        let mut hasher = DefaultHasher::new();
        (&self.name, user).hash(&mut hasher);
        let included = hasher.finish() % 100 < self.share;
        *self.assigned.entry(user).or_insert(included)
    }

    pub fn count(&self) -> usize {
        self.assigned.values().filter(|included| **included).count()
    }
}

pub fn guest() -> u64 {
    let state = RandomState::new(); //~
    state.hash_one("guest") //~
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_the_same() {
        let user = RandomState::new().hash_one(1);
        let mut experiment = Experiment::new("blue", 50);
        assert_eq!(experiment.includes(user), experiment.includes(user));
    }
}
