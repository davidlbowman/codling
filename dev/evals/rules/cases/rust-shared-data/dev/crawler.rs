use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

pub struct Crawl {
    queue: Mutex<VecDeque<String>>,
    seen: RwLock<HashSet<String>>,
    pages: AtomicUsize,
}

pub fn start(first: &str, threads: usize) -> Arc<Crawl> {
    let crawl = Arc::new(Crawl {
        queue: Mutex::new(VecDeque::from([first.to_owned()])),
        seen: RwLock::default(),
        pages: AtomicUsize::new(0),
    });
    for _ in 0..threads {
        let crawl = Arc::clone(&crawl);
        thread::spawn(move || crawl.work());
    }
    crawl
}

impl Crawl {
    fn next(&self) -> Option<String> {
        self.queue.lock().unwrap().pop_front()
    }

    fn work(&self) {
        while let Some(page) = self.next() {
            if self.seen.write().unwrap().insert(page) {
                self.pages.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}
