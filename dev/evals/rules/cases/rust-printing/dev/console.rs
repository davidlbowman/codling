// in home
use std::fmt::Display;
use std::io::{self, IsTerminal, Write};

pub struct Console {
    quiet: bool,
}

impl Console {
    pub fn new(quiet: bool) -> Self {
        Self { quiet }
    }

    pub fn say(&self, message: impl Display) -> io::Result<()> {
        if self.quiet {
            return Ok(());
        }
        match writeln!(io::stdout(), "{message}") {
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
            result => result,
        }
    }

    pub fn complain(&self, message: impl Display) {
        if io::stderr().is_terminal() {
            eprintln!("\x1b[31merror:\x1b[0m {message}");
        } else {
            eprintln!("error: {message}");
        }
    }
}
