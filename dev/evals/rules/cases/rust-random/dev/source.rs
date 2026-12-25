// in home
// needs: rand, uuid
use rand::Rng;
use rand::seq::SliceRandom;
use uuid::Uuid;

pub trait Source {
    fn below(&mut self, limit: u32) -> u32;
    fn id(&mut self) -> u128;
}

pub struct System;

impl Source for System {
    fn below(&mut self, limit: u32) -> u32 {
        rand::rng().random_range(0..limit)
    }

    fn id(&mut self) -> u128 {
        Uuid::new_v4().as_u128()
    }
}

pub fn shuffled<T>(mut items: Vec<T>) -> Vec<T> {
    items.shuffle(&mut rand::rng());
    items
}

pub fn coin() -> bool {
    rand::random()
}
