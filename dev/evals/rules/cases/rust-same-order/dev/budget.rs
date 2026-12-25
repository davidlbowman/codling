use std::collections::{BTreeMap, HashMap};

pub struct Budget {
    limits: HashMap<String, i64>,
}

impl Budget {
    pub fn total(&self) -> i64 {
        self.limits.values().sum()
    }

    pub fn is_strict(&self) -> bool {
        self.limits.values().all(|limit| *limit < 1_000)
    }

    pub fn sorted(&self) -> BTreeMap<&str, i64> {
        self.limits.iter().map(|(name, limit)| (name.as_str(), *limit)).collect()
    }

    pub fn doubled(&self) -> Self {
        let limits = self.limits.iter().map(|(name, limit)| (name.clone(), limit * 2)).collect();
        Self { limits }
    }

    pub fn raise_all(&mut self, cents: i64) {
        for limit in self.limits.values_mut() {
            *limit += cents;
        }
    }

    pub fn report(&self, names: &[String]) -> Vec<String> {
        names
            .iter()
            .filter_map(|name| self.limits.get(name).map(|limit| format!("{name} {limit}")))
            .collect()
    }
}
