use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Result, Seek, SeekFrom, Write};
use std::path::Path;

pub struct Journal {
    file: File,
}

impl Journal {
    pub fn open(path: &Path) -> Result<Self> {
        let file = OpenOptions::new() //~
            .create(true)
            .append(true)
            .read(true)
            .open(path)?;
        Ok(Self { file })
    }

    pub fn append(&mut self, entry: &str) -> Result<()> {
        let line = entry.replace('\n', " ");
        self.file.write_all(line.as_bytes())?; //~
        self.file.write_all(b"\n") //~
    }

    pub fn entries(&mut self) -> Result<Vec<String>> {
        self.file.seek(SeekFrom::Start(0))?; //?
        BufReader::new(&self.file).lines().collect() //~
    }
}

pub fn longest(entries: &[String]) -> usize {
    entries.iter().map(String::len).max().unwrap_or(0)
}
