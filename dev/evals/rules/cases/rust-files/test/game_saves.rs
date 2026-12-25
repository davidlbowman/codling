// needs: fs-err, serde, serde_json
use fs_err as fs;
use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Save {
    pub level: u32,
    pub coins: u64,
    pub items: Vec<String>,
}

impl Save {
    pub fn load(slot: &Path) -> io::Result<Self> {
        let text = fs::read(slot)?; //~
        Ok(serde_json::from_slice(&text)?)
    }

    pub fn store(&self, slot: &Path) -> io::Result<()> {
        fs::write(slot, serde_json::to_string_pretty(self)?) //~
    }

    pub fn load_streaming(slot: &Path) -> serde_json::Result<Self> {
        let file = fs::File::open(slot).map_err(serde_json::Error::io)?; //~
        serde_json::from_reader(io::BufReader::new(file)) //?
    }

    pub fn buy(&mut self, item: &str, price: u64) -> bool {
        let Some(left) = self.coins.checked_sub(price) else {
            return false;
        };
        self.coins = left;
        self.items.push(item.to_owned());
        true
    }
}
