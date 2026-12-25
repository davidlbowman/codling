use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

pub struct PidFile {
    path: PathBuf,
    guard: Option<File>,
}

impl PidFile {
    pub fn acquire(path: &Path) -> io::Result<Self> {
        for _ in 0..10 {
            match OpenOptions::new().write(true).create_new(true).open(path) {
                Ok(file) => return Ok(Self { path: path.to_owned(), guard: Some(file) }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    sleep(Duration::from_millis(100));
                }
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("another copy holds the lock, still waiting"))
    }

    pub fn is_held(&self) -> bool {
        self.guard.is_some()
    }
}

impl Drop for PidFile {
    fn drop(&mut self) {
        self.guard = None;
        if let Err(error) = std::fs::remove_file(&self.path) {
            eprintln!("could not unlock {}: {error}", self.path.display());
        }
    }
}
