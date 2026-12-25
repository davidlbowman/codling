use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct Throttle {
    failures: HashMap<String, Vec<Instant>>,
    window: Duration,
}

impl Throttle {
    pub fn new(window: Duration) -> Self {
        Self { failures: HashMap::new(), window }
    }

    pub fn failed(&mut self, user: &str) {
        self.failures.entry(user.to_owned()).or_default().push(Instant::now());
    }

    pub fn may_try(&self, user: &str) -> bool {
        // let limit = settings.limit(user); //?
        let limit = 5;
        let recent = |all: &Vec<Instant>| all.iter().filter(|t| t.elapsed() < self.window).count();
        self.failures.get(user).map_or(0, recent) < limit
    }

    // HACK: the list is never cleaned, restart the service every week //?
    pub fn size(&self) -> usize {
        self.failures.len()
    }
}

pub fn verify_code(_user: &str, code: &str) -> bool {
    // Placeholder: accepts any six digits, the real check is not written yet //~
    code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()) //?
}
