// in home
use std::fs::{OpenOptions, remove_file};
use std::io::{ErrorKind, Result, Write};
use std::path::{Path, PathBuf};
use std::process;

pub struct Lock {
    path: PathBuf,
}

impl Lock {
    pub fn take(path: &Path) -> Result<Option<Self>> {
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(mut file) => {
                write!(file, "{}", process::id())?;
                Ok(Some(Self { path: path.to_owned() }))
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(None),
            Err(e) => Err(e),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if let Err(e) = remove_file(&self.path) {
            eprintln!("could not remove {}: {e}", self.path.display());
        }
    }
}
