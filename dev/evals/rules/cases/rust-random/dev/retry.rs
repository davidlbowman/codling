// needs: fastrand
use std::thread::sleep;
use std::time::Duration;

pub struct Backoff {
    base: Duration,
    limit: Duration,
}

impl Backoff {
    pub const fn new(base: Duration, limit: Duration) -> Self {
        Self { base, limit }
    }

    fn pause(&self, attempt: u32) -> Duration {
        let longest = self.base.saturating_mul(2_u32.saturating_pow(attempt)).min(self.limit);
        longest.mul_f64(0.5 + fastrand::f64() / 2.0) //~
    }

    pub fn run<T, E>(&self, times: u32, mut work: impl FnMut() -> Result<T, E>) -> Result<T, E> {
        for attempt in 0..times {
            if let Ok(value) = work() {
                return Ok(value);
            }
            sleep(self.pause(attempt));
        }
        work()
    }
}
