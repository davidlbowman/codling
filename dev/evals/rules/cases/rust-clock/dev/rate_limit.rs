use std::time::{Duration, Instant};

pub struct Limiter {
    window: Duration,
    limit: usize,
    hits: Vec<Instant>,
}

impl Limiter {
    pub fn per_minute(limit: usize) -> Self {
        Self { window: Duration::from_secs(60), limit, hits: Vec::new() }
    }

    pub fn allow(&mut self, at: Option<Instant>) -> bool {
        let at = at.unwrap_or_else(Instant::now); //~
        let window = self.window;
        self.hits.retain(|hit| at.duration_since(*hit) < window);
        if self.hits.len() >= self.limit {
            return false;
        }
        self.hits.push(at);
        true
    }

    pub fn wait_time(&self, at: Instant) -> Duration {
        match self.hits.first() {
            Some(first) if self.hits.len() >= self.limit => {
                self.window.saturating_sub(at.duration_since(*first))
            }
            _ => Duration::ZERO,
        }
    }
}
