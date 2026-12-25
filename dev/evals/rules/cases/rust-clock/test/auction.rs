use std::time::{Duration, SystemTime};

type Moment = SystemTime;

pub trait Clock {
    fn current(&self) -> Moment;
}

#[derive(Default)]
pub struct WallClock;

impl Clock for WallClock {
    fn current(&self) -> Moment {
        Moment::now() //~
    }
}

pub struct Auction<C> {
    clock: C,
    ends: Moment,
    best: u64,
}

impl<C: Clock> Auction<C> {
    pub fn open(clock: C, length: Duration) -> Self {
        let ends = clock.current() + length;
        Self { clock, ends, best: 0 }
    }

    pub fn bid(&mut self, cents: u64) -> bool {
        let accepted = self.clock.current() < self.ends && cents > self.best;
        if accepted {
            self.best = cents;
        }
        accepted
    }
}
