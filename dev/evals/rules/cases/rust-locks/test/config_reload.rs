use std::sync::RwLock;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

#[derive(Clone, Default)]
pub struct Config {
    pub workers: usize,
    pub region: String,
}

pub struct Live {
    config: RwLock<Config>,
    changes: std::sync::Mutex<()>,
}

impl Live {
    pub fn follow(&self, updates: &Receiver<Config>) {
        loop {
            let current = self.config.read().unwrap(); //<
            let next = match updates.recv_timeout(Duration::from_secs(current.workers as u64)) { //~
                Ok(next) => next,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            drop(current);
            *self.config.write().unwrap() = next;
        }
    }

    pub fn follow_simply(&self, updates: Receiver<Config>) {
        for next in updates {
            *self.config.write().unwrap() = next;
        }
        let _done = self.changes.lock();
    }
}
