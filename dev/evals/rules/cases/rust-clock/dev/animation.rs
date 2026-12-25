use std::time::Duration;

/// A creature that can sleep and wakes up at a given frame.
pub struct Creature {
    now: Duration,
    asleep_until: Option<Duration>,
}

impl Creature {
    pub fn new() -> Self {
        Self { now: Duration::ZERO, asleep_until: None }
    }

    pub fn now(&self) -> Duration {
        self.now
    }

    pub fn sleep(&mut self, length: Duration) {
        self.asleep_until = Some(self.now + length);
    }

    pub fn advance(&mut self, frame: Duration) {
        self.now += frame;
        if self.asleep_until.is_some_and(|until| until <= self.now()) {
            self.asleep_until = None;
        }
    }

    pub fn elapsed(&self, since: Duration) -> f32 {
        self.now.saturating_sub(since).as_secs_f32()
    }
}

pub fn nap(creature: &mut Creature) -> f32 {
    let start = creature.now();
    creature.sleep(Duration::from_secs(2));
    creature.advance(Duration::from_millis(16));
    creature.elapsed(start)
}
