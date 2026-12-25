use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub enum Job {
    Email { to: String },
    Pause(Duration),
}

pub fn start(count: usize, jobs: Receiver<Job>) {
    let jobs = Arc::new(Mutex::new(jobs));
    for _ in 0..count {
        let jobs = Arc::clone(&jobs);
        thread::spawn(move || {
            while let Ok(job) = jobs.lock().unwrap().recv() { //<
                match job {
                    Job::Email { to } => println!("sent to {to}"),
                    Job::Pause(time) => thread::sleep(time), //~
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_others() {
        let shared = Mutex::new(1);
        let guard = shared.lock().unwrap();
        thread::sleep(Duration::from_millis(5));
        assert_eq!(*guard, 1);
    }
}
