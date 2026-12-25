use std::collections::HashMap;
use std::collections::hash_map::RandomState as Keys;
use std::hash::{BuildHasher, Hasher};

#[derive(Default)]
pub struct Sessions {
    users: HashMap<u64, String>,
}

fn key() -> u64 {
    Keys::new().build_hasher().finish() //~
}

impl Sessions {
    pub fn start(&mut self, user: &str) -> u64 {
        let key = key();
        self.users.insert(key, user.to_owned());
        key
    }

    pub fn user(&self, key: u64) -> Option<&str> {
        self.users.get(&key).map(String::as_str)
    }
}

pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(5381, |sum, byte| sum.wrapping_mul(33) ^ u64::from(*byte))
}
