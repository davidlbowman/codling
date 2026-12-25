use std::io;
use std::path::Path;

type Reader = fn(&Path) -> io::Result<String>;

pub struct Loader {
    read: Reader,
}

impl Default for Loader {
    fn default() -> Self {
        Self { read: |path| std::fs::read_to_string(path) } //~
    }
}

impl Loader {
    pub fn with(read: Reader) -> Self {
        Self { read }
    }

    pub fn load(&self, path: &Path) -> io::Result<Vec<(String, String)>> {
        let text = (self.read)(path)?;
        Ok(text.lines().filter_map(pair).collect())
    }

    pub fn load_all(&self, paths: &[&Path]) -> io::Result<Vec<(String, String)>> {
        let mut all = Vec::new();
        for path in paths {
            all.extend(self.load(path)?);
        }
        Ok(all)
    }
}

fn pair(line: &str) -> Option<(String, String)> {
    let line = line.split('#').next()?;
    let (key, value) = line.split_once('=')?;
    Some((key.trim().to_owned(), value.trim().to_owned()))
}
