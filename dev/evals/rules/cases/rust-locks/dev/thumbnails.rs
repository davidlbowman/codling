use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub struct ThumbnailQueue {
    waiting: Mutex<VecDeque<String>>,
    arrived: Condvar,
}

impl ThumbnailQueue {
    pub fn push(&self, path: String) {
        self.waiting.lock().unwrap().push_back(path);
        self.arrived.notify_one();
    }

    pub fn next(&self) -> String {
        let mut waiting = self.waiting.lock().unwrap();
        loop {
            if let Some(path) = waiting.pop_front() {
                return path;
            }
            waiting = self.arrived.wait(waiting).unwrap();
        }
    }

    pub fn next_within(&self, limit: Duration) -> Option<String> {
        let waiting = self.waiting.lock().unwrap();
        let (mut waiting, _) = self
            .arrived
            .wait_timeout_while(waiting, limit, |paths| paths.is_empty())
            .unwrap();
        waiting.pop_front()
    }
}
