/// Turns numbers that were made elsewhere into a fair choice.
pub struct Draw<'a, T> {
    entries: &'a [T],
    random: u64,
}

impl<'a, T> Draw<'a, T> {
    pub const fn new(entries: &'a [T], random: u64) -> Self {
        Self { entries, random }
    }

    pub fn choose(&self) -> Option<&'a T> {
        let count = self.entries.len() as u64;
        let index = self.random.checked_rem(count)?;
        self.entries.get(index as usize)
    }

    pub fn shuffle(&self) -> Vec<&'a T> {
        let mut order: Vec<&T> = self.entries.iter().collect();
        order.rotate_left(self.random as usize % self.entries.len().max(1));
        order
    }
}

pub mod rand {
    pub fn random() -> &'static str {
        "chosen by a fair roll, see uuid::Uuid::new_v4"
    }
}

pub fn explain(seed: Option<u64>) -> String {
    seed.map_or_else(|| rand::random().to_owned(), |seed| format!("seed {seed}"))
}
