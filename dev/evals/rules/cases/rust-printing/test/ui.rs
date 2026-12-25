// in home
use std::fmt::Arguments;
use std::io::{self, StdoutLock, Write};

pub struct Ui<'a> {
    out: StdoutLock<'a>,
    depth: usize,
}

impl Ui<'_> {
    pub fn new() -> Self {
        Self { out: io::stdout().lock(), depth: 0 }
    }

    pub fn line(&mut self, text: Arguments<'_>) -> io::Result<()> {
        writeln!(self.out, "{:indent$}{text}", "", indent = self.depth * 2)
    }

    pub fn nested(&mut self, body: impl FnOnce(&mut Self) -> io::Result<()>) -> io::Result<()> {
        self.depth += 1;
        let result = body(self);
        self.depth -= 1;
        result
    }
}

pub fn warn(text: &str) {
    eprintln!("warning: {text}");
}
