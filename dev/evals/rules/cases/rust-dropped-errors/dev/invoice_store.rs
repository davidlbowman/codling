use std::fs;
use std::io;
use std::path::PathBuf;

pub struct InvoiceStore {
    directory: PathBuf,
}

impl InvoiceStore {
    pub fn new(directory: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&directory)?;
        Ok(Self { directory })
    }

    pub fn put(&self, number: u32, text: &str) -> io::Result<()> {
        let draft = self.directory.join(format!("{number}.draft"));
        fs::write(&draft, text)?;
        fs::rename(&draft, self.directory.join(format!("{number}.txt")))
    }

    pub fn get(&self, number: u32) -> io::Result<String> {
        fs::read_to_string(self.directory.join(format!("{number}.txt")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_reads_back() {
        let directory = std::env::temp_dir().join("invoice-store-test");
        let _ = fs::remove_dir_all(&directory);
        let store = InvoiceStore::new(directory.clone()).unwrap();
        store.put(7, "two chairs").unwrap();
        assert_eq!(store.get(7).unwrap(), "two chairs");
        fs::remove_dir_all(directory).ok();
    }
}
