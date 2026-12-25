// in public
use std::hash::{Hash, Hasher};

#[derive(Default)]
pub struct Adler {
    low: u32,
    high: u32,
}

impl Hasher for Adler {
    fn finish(&self) -> u64 {
        u64::from(self.high << 16 | self.low)
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.low = tables::reduce(self.low + u32::from(*byte));
            self.high = tables::reduce(self.high + self.low);
        }
    }
}

pub(crate) mod tables {
    pub const PRIME: u32 = 65_521; //~

    pub fn reduce(value: u32) -> u32 { //~
        value % PRIME
    }
}

pub fn of(value: &impl Hash) -> u64 {
    let mut adler = Adler::default();
    value.hash(&mut adler);
    adler.finish()
}

#[cfg(test)]
mod tests {
    pub fn sample() -> &'static str {
        "abc"
    }

    #[test]
    fn differs() {
        assert_ne!(super::of(&sample()), super::of(&"abd"));
    }
}
