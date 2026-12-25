use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;

#[derive(Clone)]
pub struct Event {
    pub topic: String,
    pub body: Vec<u8>,
}

pub fn broadcast(event: Event, listeners: &[Sender<Event>]) {
    for listener in listeners {
        if listener.send(event.clone()).is_err() {
            eprintln!("listener on {} is gone", event.topic);
        }
    }
}

pub fn spawn_all(shared: Arc<Vec<Event>>, count: usize) {
    for worker in 0..count {
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            for event in shared.iter().skip(worker).step_by(count) {
                println!("{} {}", event.topic, event.body.len());
            }
        });
    }
}

pub fn keep_and_forward(event: &Event, log: &mut Vec<Event>, next: &Sender<Event>) {
    log.push(event.clone());
    if next.send(event.clone()).is_err() {
        eprintln!("nobody listens");
    }
}
