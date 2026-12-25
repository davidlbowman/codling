use std::sync::mpsc::{self, SyncSender};
use std::sync::{Mutex, RwLock};
use std::thread;

pub struct Theater {
    seats: RwLock<Vec<Option<String>>>,
    sold: Mutex<u32>,
}

impl Theater {
    pub fn book(&self, seat: usize, name: &str) -> bool {
        let mut seats = self.seats.write().unwrap();
        match seats.get_mut(seat) {
            Some(place @ None) => *place = Some(name.to_owned()),
            _ => return false,
        }
        drop(seats);
        *self.sold.lock().unwrap() += 1;
        true
    }

    pub fn print_tickets(&self, printer: &SyncSender<String>) {
        let names: Vec<String> = self.seats.read().unwrap().iter().flatten().cloned().collect();
        for name in names {
            if printer.send(name).is_err() {
                eprintln!("printer is off");
            }
        }
    }

    pub fn close(&self) -> usize {
        let (sender, receiver) = mpsc::sync_channel(1);
        thread::scope(|scope| {
            scope.spawn(move || self.print_tickets(&sender));
            receiver.iter().count()
        })
    }
}
