use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

type Outcome = Result<(), CheckpointError>;

#[derive(Debug)]
pub enum CheckpointError {
    Io(io::Error),
    TooLarge(usize),
}

impl From<io::Error> for CheckpointError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub struct Trainer {
    weights: Vec<u8>,
    directory: PathBuf,
}

impl Trainer {
    fn save(&self, path: &Path) -> Outcome {
        if self.weights.len() > 1 << 30 {
            return Err(CheckpointError::TooLarge(self.weights.len()));
        }
        File::create(path)?.write_all(&self.weights)?;
        Ok(())
    }

    pub fn finish_epoch(&mut self, epoch: usize, stale: Vec<PathBuf>) {
        let path = self.directory.join(format!("{epoch}.ckpt"));
        let _ = self.save(&path); //~
        stale.iter().for_each(|old| drop(fs::remove_file(old))); //~
        self.weights.iter_mut().for_each(|w| *w = w.wrapping_add(1));
    }

    pub fn finish(self) -> Outcome {
        self.save(&self.directory.join("final.ckpt"))
    }
}
