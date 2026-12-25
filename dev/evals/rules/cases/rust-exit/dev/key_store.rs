use std::process::abort as give_up;
use std::sync::{Mutex, MutexGuard};

pub struct KeyStore {
    keys: Mutex<Vec<[u8; 32]>>,
}

impl KeyStore {
    pub fn new() -> Self {
        Self { keys: Mutex::new(Vec::new()) }
    }

    fn lock(&self) -> MutexGuard<'_, Vec<[u8; 32]>> {
        self.keys.lock().unwrap_or_else(|_| give_up()) //~
    }

    pub fn add(&self, key: [u8; 32]) -> usize {
        let mut keys = self.lock();
        if key.iter().all(|byte| *byte == 0) {
            give_up(); //~
        }
        keys.push(key);
        keys.len() - 1
    }

    pub fn get(&self, index: usize) -> Option<[u8; 32]> {
        self.lock().get(index).copied()
    }
}
