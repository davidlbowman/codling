use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt as _;
use std::path::PathBuf;

type Launch = std::process::Command;

#[derive(Debug, Clone)]
pub struct Restart {
    pub program: PathBuf,
    pub arguments: Vec<OsString>,
}

impl Restart {
    pub fn without(mut self, flag: &str) -> Self {
        self.arguments.retain(|argument| argument != flag);
        self
    }

    /// Only comes back when it did not work.
    pub fn now(&self) -> io::Error {
        Launch::new(&self.program).args(&self.arguments).exec() //~
    }

    pub fn detached(&self) -> io::Result<u32> {
        <Launch>::new(&self.program).args(&self.arguments).process_group(0).spawn().map(|c| c.id()) //~
    }
}

pub fn describe(restart: &Restart) -> String {
    format!("{} with {} arguments", restart.program.display(), restart.arguments.len())
}
