// in home
// needs: rand, rand_chacha, getrandom
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;
use std::sync::{Mutex, PoisonError};

pub struct Generator {
    inner: Mutex<ChaCha20Rng>,
}

impl Generator {
    pub fn from_system() -> Result<Self, getrandom::Error> {
        let mut seed = [0; 32];
        getrandom::fill(&mut seed)?;
        Ok(Self { inner: Mutex::new(ChaCha20Rng::from_seed(seed)) })
    }

    pub fn repeatable(seed: u64) -> Self {
        Self { inner: Mutex::new(ChaCha20Rng::seed_from_u64(seed)) }
    }

    pub fn number(&self) -> u64 {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner).next_u64()
    }
}

pub fn jitter(milliseconds: u64) -> u64 {
    milliseconds / 2 + rand::random::<u64>() % (milliseconds / 2 + 1)
}
