use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex as Shared};
use std::thread::JoinHandle;

#[derive(Default)]
pub struct Totals {
    pub processed: u64,
    pub failed: u64,
}

pub struct Importer {
    totals: Arc<Shared<Totals>>,
    workers: Vec<JoinHandle<u64>>,
    stop: Sender<()>,
}

impl Importer {
    pub fn finish(self) -> u64 {
        let mut totals = self.totals.lock().unwrap(); //<
        let _ = self.stop.send(());
        for worker in self.workers {
            totals.processed += worker.join().unwrap_or(0); //~
        }
        totals.processed
    }
}

pub fn count_failures(totals: &Shared<Totals>, failures: &Receiver<String>) {
    while let Ok(line) = failures.recv() {
        let mut totals = totals.lock().unwrap();
        totals.failed += 1;
        eprintln!("row {} failed: {line}", totals.failed);
    }
}
