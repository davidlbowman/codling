use std::collections::HashMap;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    last_call: Mutex<HashMap<String, Instant>>,
    gap: Duration,
}

impl RateLimiter {
    pub fn new(gap: Duration) -> Self {
        Self { last_call: Mutex::new(HashMap::new()), gap }
    }

    pub fn wait_for_turn(&self, host: &str) {
        let mut calls = self.last_call.lock().unwrap(); //<
        if let Some(previous) = calls.get(host) {
            let passed = previous.elapsed();
            if passed < self.gap {
                thread::sleep(self.gap - passed); //~
            }
        }
        calls.insert(host.to_owned(), Instant::now());
    }

    pub fn forget(&self, host: &str) {
        self.last_call.lock().unwrap().remove(host);
    }
}
