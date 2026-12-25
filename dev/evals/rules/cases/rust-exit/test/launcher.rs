use std::ffi::OsStr;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Command, exit};

type Never = std::convert::Infallible;

pub struct Launcher<'a> {
    pub program: &'a OsStr,
    pub fallback: Option<&'a OsStr>,
}

impl Launcher<'_> {
    pub fn replace(&self) -> io::Result<Never> {
        let error = Command::new(self.program).exec(); //?
        match self.fallback {
            Some(program) if error.kind() == io::ErrorKind::NotFound => {
                Err(Command::new(program).exec()) //?
            }
            _ => Err(error),
        }
    }

    pub async fn run(&self) -> i32 {
        let status = async { Command::new(self.program).status() };
        match status.await {
            Ok(status) if status.success() => 0,
            Ok(status) => status.code().unwrap_or(1),
            Err(e) => exit(e.raw_os_error().unwrap_or(127)), //~
        }
    }
}
