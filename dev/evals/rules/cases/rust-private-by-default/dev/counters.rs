use std::sync::atomic::{AtomicU64, Ordering};

macro_rules! counter {
    ($visibility:vis $name:ident) => {
        $visibility static $name: AtomicU64 = AtomicU64::new(0);
    };
}

counter!(pub REQUESTS); //~
counter!(pub(crate) FAILURES);
counter!(RETRIES);

pub(crate) fn record(ok: bool, retried: bool) {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
    if !ok {
        FAILURES.fetch_add(1, Ordering::Relaxed);
    }
    if retried {
        RETRIES.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) mod report {
    use super::*;

    pub fn text() -> String { //~
        format!("{} of {} failed", FAILURES.load(Ordering::Relaxed), REQUESTS.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub struct Fixture;

    impl Fixture {
        pub fn fail(&self) {
            record(false, false);
        }
    }

    #[test]
    fn counts() {
        Fixture.fail();
        assert!(report::text().contains("failed"));
    }
}
