mod prelude {
    pub use std::collections::*;
    pub use std::time::*;
}

pub mod orders {
    use super::prelude::*;

    #[derive(Default)]
    pub struct Book {
        by_id: BTreeMap<u128, String>,
        last: u128,
    }

    impl Book {
        pub fn add(&mut self, customer: &str) -> u128 {
            let millis = match SystemTime::now().duration_since(UNIX_EPOCH) { //~
                Ok(since) => since.as_millis(),
                Err(_) => self.last,
            };
            self.last = millis.max(self.last + 1);
            self.by_id.insert(self.last, customer.to_owned());
            self.last
        }

        pub fn placed_at(id: u128) -> SystemTime {
            UNIX_EPOCH + Duration::from_millis(id as u64)
        }

        pub fn since(&self, at: SystemTime) -> usize {
            let from = at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
            self.by_id.range(from..).count()
        }
    }
}
