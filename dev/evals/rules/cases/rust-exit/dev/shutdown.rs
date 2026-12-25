// in home
use std::fmt::Display;
use std::io::{self, Write};
use std::process;

pub struct Shutdown {
    steps: Vec<Box<dyn FnOnce()>>,
}

impl Shutdown {
    pub fn new() -> Self {
        Self { steps: Vec::new() }
    }

    pub fn before(&mut self, step: impl FnOnce() + 'static) {
        self.steps.push(Box::new(step));
    }

    pub fn finish(self, result: Result<(), impl Display>) -> ! {
        for step in self.steps {
            step();
        }
        match result {
            Ok(()) => process::exit(0),
            Err(e) => {
                if writeln!(io::stderr(), "{e}").is_err() {
                    process::abort();
                }
                process::exit(1)
            }
        }
    }
}
