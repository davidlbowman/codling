use std::collections::hash_map::{Entry, HashMap};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

#[derive(Default)]
pub struct TempFiles {
    owners: HashMap<PathBuf, u32>,
}

impl TempFiles {
    pub fn claim(&mut self, path: &Path, owner: u32) -> bool {
        match self.owners.entry(path.to_owned()) {
            Entry::Occupied(_) => false,
            Entry::Vacant(slot) => {
                slot.insert(owner);
                true
            }
        }
    }

    pub fn delete_all(&mut self) -> usize {
        let mut failed = 0;
        for (path, _) in self.owners.drain() {
            failed += usize::from(std::fs::remove_file(path).is_err());
        }
        failed
    }

    pub fn announce(&self, listener: &Sender<PathBuf>) -> bool {
        let mut paths = self.owners.keys(); //~
        paths.all(|path| listener.send(path.clone()).is_ok())
    }
}
