use std::io::{self, Write};
use std::process::{Child, ChildStdin, Output};

pub struct Helper {
    child: Child,
    stdin: ChildStdin,
}

impl Helper {
    pub fn new(mut child: Child) -> io::Result<Self> {
        let stdin = child.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
        Ok(Self { child, stdin })
    }

    pub fn tell(&mut self, line: &str) -> io::Result<()> {
        writeln!(self.stdin, "{line}")
    }

    pub fn finish(self) -> io::Result<String> {
        drop(self.stdin);
        self.child.wait_with_output().map(|output| stdout(&output))
    }
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim_end().to_owned()
}

pub fn complaint(output: &Output) -> Option<String> {
    let text = String::from_utf8_lossy(&output.stderr);
    (!output.status.success()).then(|| format!("failed: {}", text.trim()))
}
