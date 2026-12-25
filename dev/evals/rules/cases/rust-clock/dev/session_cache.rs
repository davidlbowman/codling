use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct SessionCache {
    entries: HashMap<String, (Instant, u64)>,
    ttl: Duration,
}

impl SessionCache {
    pub fn new(ttl: Duration) -> Self {
        Self { entries: HashMap::new(), ttl }
    }

    pub fn insert(&mut self, token: &str, user: u64) {
        self.entries.insert(token.to_owned(), (Instant::now(), user)); //~
    }

    pub fn user(&self, token: &str) -> Option<u64> {
        let (created, user) = self.entries.get(token)?;
        if created.elapsed() > self.ttl { //~
            return None;
        }
        Some(*user)
    }

    pub fn evict(&mut self) {
        let ttl = self.ttl;
        self.entries.retain(|_, (created, _)| created.elapsed() <= ttl); //~
    }
}
