use std::time::{Duration, Instant};

#[cfg(target_arch = "x86_64")]
fn cycles() -> u64 {
    // Reading the counter has no side effects and every x86-64 processor has it.
    unsafe { std::arch::x86_64::_rdtsc() }
}

#[cfg(not(target_arch = "x86_64"))]
fn cycles() -> u64 {
    0
}

pub struct Stopwatch {
    started: Instant,
    cycles: u64,
}

impl Stopwatch {
    #[must_use = "a stopwatch that nobody reads measures nothing"]
    pub fn start() -> Self {
        Self { started: Instant::now(), cycles: cycles() }
    }

    #[expect(clippy::cast_possible_truncation, reason = "nobody waits for 500 million years")]
    pub fn millis(&self) -> u64 {
        self.started.elapsed().as_millis() as u64
    }

    #[warn(clippy::pedantic)]
    #[deny(unused_must_use)]
    pub fn lap(&mut self) -> (Duration, u64) {
        let now = cycles();
        let lap = (self.started.elapsed(), now.wrapping_sub(self.cycles));
        self.cycles = now;
        lap
    }
}
