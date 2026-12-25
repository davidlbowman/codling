use std::fmt::Debug;

/// A letter in an envelope. Use `open().unwrap()` only in examples.
#[derive(Debug)]
pub struct Envelope<T> {
    letter: Option<T>,
    pub stamp: u32,
}

impl<T: Debug + Default> Envelope<T> {
    pub fn seal(letter: T, stamp: u32) -> Self {
        Self { letter: Some(letter), stamp }
    }

    pub fn open(&mut self) -> Option<T> {
        self.letter.take()
    }

    pub fn open_or_blank(&mut self) -> T {
        self.open().unwrap_or_default()
    }

    pub fn weight(&self, weigh: impl Fn(&T) -> u32) -> u32 {
        self.letter.as_ref().map_or(0, weigh) + 5
    }
}

pub struct Expectation {
    expected: Vec<u32>,
}

impl Expectation {
    pub fn expect(&mut self, stamp: u32) -> &mut Self {
        self.expected.push(stamp);
        self
    }

    pub fn missing(&self, arrived: &[Envelope<String>]) -> Vec<u32> {
        let unwrapped = |stamp: &&u32| !arrived.iter().any(|e| e.stamp == **stamp);
        self.expected.iter().filter(unwrapped).copied().collect()
    }
}
