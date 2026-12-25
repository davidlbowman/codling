use std::collections::HashMap;
use std::sync::{Mutex, RwLock};

pub struct Garage {
    free: Mutex<Vec<u16>>,
    parked: RwLock<HashMap<String, u16>>,
}

impl Garage {
    pub fn new(spots: u16) -> Self {
        Self { free: Mutex::new((0..spots).collect()), parked: RwLock::default() }
    }

    pub fn enter(&self, plate: &str) -> Option<u16> {
        let spot = self.free.lock().unwrap().pop()?;
        self.parked.write().unwrap().insert(plate.to_owned(), spot);
        Some(spot)
    }

    pub fn leave(&self, plate: &str) -> u16 {
        let spot = self.parked.write().unwrap().remove(plate).unwrap(); //~
        self.free.lock().unwrap().push(spot);
        spot
    }

    pub fn find(&self, plate: &str) -> Option<u16> {
        self.parked.read().unwrap().get(plate).copied()
    }

    pub fn lowest_free(&self) -> u16 {
        *self.free.lock().unwrap().iter().min().unwrap() //~
    }
}
