use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;

#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Gate {
    fn state(&self) -> MutexGuard<'_, bool> {
        self.open.lock().unwrap()
    }

    fn wait(&self) {
        let mut open = self.state();
        while !*open {
            open = self.changed.wait(open).unwrap(); //?
        }
    }
}

pub fn run(sizes: Vec<u32>) -> Vec<u32> {
    let gate = Arc::new(Gate::default());
    let (sender, results) = channel();
    let workers: Vec<_> = sizes
        .into_iter()
        .map(|size| {
            let (gate, sender) = (Arc::clone(&gate), sender.clone());
            thread::spawn(move || {
                gate.wait();
                sender.send(size / 4).unwrap(); //~
            })
        })
        .collect();
    drop(sender);
    *gate.state() = true;
    gate.changed.notify_all();
    for worker in workers {
        worker.join().unwrap(); //~
    }
    results.iter().collect()
}
