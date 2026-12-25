use std::io::{Write, stderr as screen};

macro_rules! status {
    ($($text:tt)*) => {
        eprint!("\r\x1b[2K{}", format_args!($($text)*)) //~
    };
}

pub struct Progress {
    total: usize,
    done: usize,
}

impl Progress {
    pub fn new(total: usize) -> Self {
        Self { total, done: 0 }
    }

    pub fn step(&mut self, name: &str) {
        self.done += 1;
        status!("{}/{} {name}", self.done, self.total); //?
    }

    pub fn finish(self) -> std::io::Result<usize> {
        screen().write_all(b"\n")?; //~
        Ok(self.done)
    }
}

pub fn convert(files: &[&str]) -> std::io::Result<usize> {
    let mut progress = Progress::new(files.len());
    files.iter().for_each(|file| progress.step(file));
    progress.finish()
}
