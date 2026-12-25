use std::collections::VecDeque;
use std::sync::{Arc as Shared, Condvar, Mutex as Locked};
use std::thread;

pub struct Queue<J> {
    jobs: Locked<VecDeque<J>>,
    added: Condvar,
}

pub struct Handle<J>(Shared<Shared<Queue<J>>>); //~

pub fn start<J, F>(print: F) -> Handle<J>
where
    J: Send + 'static,
    F: Fn(J) + Send + 'static,
{
    let queue = Shared::new(Queue { jobs: Locked::new(VecDeque::new()), added: Condvar::new() });
    let worker = Shared::clone(&queue);
    thread::spawn(move || {
        loop {
            let jobs = worker.jobs.lock().unwrap();
            let mut jobs = worker.added.wait_while(jobs, |jobs| jobs.is_empty()).unwrap();
            let next = jobs.pop_front();
            drop(jobs);
            next.into_iter().for_each(&print);
        }
    });
    Handle(Shared::new(queue)) //?
}

impl<J> Handle<J> {
    pub fn add(&self, job: J) {
        self.0.jobs.lock().unwrap().push_back(job);
        self.0.added.notify_one();
    }
}
