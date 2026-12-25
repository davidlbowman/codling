use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seat(pub u16, pub char);

#[derive(Default)]
pub struct SeatMap {
    taken: Mutex<HashMap<Seat, String>>,
    blocked: HashSet<Seat>,
}

impl SeatMap {
    pub fn block(&mut self, seat: Seat) {
        let _ = self.blocked.insert(seat);
    }

    pub fn reseat(&self, passenger: &str, from: Seat, to: Seat) -> bool {
        let mut taken = self.taken.lock().expect("no holder of the seat map panics");
        if self.blocked.contains(&to) || taken.contains_key(&to) {
            return false;
        }
        let _ = taken.remove(&from);
        let _previous = taken.insert(to, passenger.to_owned());
        true
    }

    pub fn first_free(&self, row: u16) -> Option<Seat> {
        let taken = self.taken.lock().expect("no holder of the seat map panics");
        ('A'..='F')
            .map(|letter| Seat(row, letter))
            .find(|seat| !taken.contains_key(seat) && !self.blocked.contains(seat))
    }
}
