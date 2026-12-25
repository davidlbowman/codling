use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Book {
    entries: HashMap<String, String>,
    file: PathBuf,
}

impl Book {
    pub fn open(file: &Path) -> std::io::Result<Self> {
        let text = std::fs::read_to_string(file)?;
        let entries = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(name, phone)| (name.trim().to_owned(), phone.trim().to_owned()))
            .collect();
        Ok(Self { entries, file: file.to_path_buf() })
    }

    pub fn phone(&self, name: &str) -> &str {
        self.entries.get(name).map_or("unknown", String::as_str)
    }

    pub fn into_file(self) -> PathBuf {
        self.file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown() {
        let book = Book { entries: HashMap::new(), file: PathBuf::from("a.txt") };
        let name = "Ann".to_string();
        assert_eq!(book.phone(&name.clone()), "unknown");
        assert_eq!(book.into_file().clone(), PathBuf::from("a.txt"));
    }
}
