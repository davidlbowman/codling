use std::collections::VecDeque;
use std::iter;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

#[derive(Default)]
pub struct Queue {
    pages: Mutex<VecDeque<String>>,
    added: Condvar,
}

impl Queue {
    pub fn push(&self, page: String) {
        self.pages.lock().unwrap_or_else(PoisonError::into_inner).push_back(page);
        self.added.notify_one();
    }

    pub fn pop(&self, patience: Duration) -> Option<String> {
        let pages = self.pages.lock().unwrap_or_else(PoisonError::into_inner);
        let (mut pages, _) = self //?
            .added
            .wait_timeout_while(pages, patience, |pages| pages.is_empty())
            .unwrap_or_else(PoisonError::into_inner);
        pages.pop_front()
    }
}

pub fn job_number() -> u64 {
    SystemTime::UNIX_EPOCH.elapsed().map_or(0, |since| since.as_secs()) //~
}

pub fn drain(queue: &Queue) -> Vec<(Instant, String)> {
    iter::repeat_with(Instant::now) //~
        .map_while(|at| queue.pop(Duration::ZERO).map(|page| (at, page)))
        .collect()
}
