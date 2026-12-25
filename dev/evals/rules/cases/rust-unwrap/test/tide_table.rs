use std::num::NonZeroU32;
use std::sync::{Mutex, TryLockError};

pub struct Tides {
    heights: Mutex<Vec<f32>>,
    interval: NonZeroU32,
}

impl Tides {
    pub fn new(heights: Vec<f32>, minutes: u32) -> Option<Self> {
        Some(Self { heights: Mutex::new(heights), interval: NonZeroU32::new(minutes)? })
    }

    pub fn hourly() -> Self {
        const HOUR: NonZeroU32 = NonZeroU32::new(60).unwrap(); //?
        Self { heights: Mutex::default(), interval: HOUR }
    }

    pub fn record(&self, height: f32) -> bool {
        match self.heights.try_lock() {
            Ok(mut heights) => {
                heights.push(height);
                true
            }
            Err(TryLockError::WouldBlock) => false,
            Err(TryLockError::Poisoned(_)) => panic!("no thread panics while it adds a height"),
        }
    }

    pub fn highest(&self) -> f32 {
        self.heights.lock().unwrap().iter().copied().reduce(f32::max).unwrap() //~
    }

    pub fn into_heights(self) -> Vec<f32> {
        self.heights.into_inner().unwrap() //?
    }

    pub fn minutes(&self) -> u32 {
        self.interval.get()
    }
}
