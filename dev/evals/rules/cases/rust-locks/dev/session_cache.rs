use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::Duration;

type Sessions = HashMap<u64, String>;

pub struct SessionCache {
    sessions: Mutex<Sessions>,
}

impl SessionCache {
    fn open(&self) -> MutexGuard<'_, Sessions> {
        self.sessions.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn user_of(&self, id: u64, load: impl Fn(u64) -> Option<String>) -> Option<String> {
        let mut sessions = self.open(); //<
        for attempt in 1..=3 {
            if let Some(user) = sessions.get(&id) {
                return Some(user.clone());
            }
            match load(id) {
                Some(user) => {
                    sessions.insert(id, user);
                }
                None => sleep(Duration::from_millis(50 * attempt)), //~
            }
        }
        None
    }

    pub fn wait_until_empty(&self) {
        while !self.open().is_empty() {
            sleep(Duration::from_millis(20));
        }
    }
}
