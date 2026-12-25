use std::io;
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Output};

pub struct Hooks {
    pub folder: PathBuf,
}

fn shell(script: &str) -> Command {
    let mut command = Command::new("sh"); //?
    command.arg("-c").arg(script); //?
    command
}

fn start(command: &mut Command) -> io::Result<Output> {
    command.output() //~
}

impl Hooks {
    pub fn before_push(&self, branch: &str) -> io::Result<bool> {
        let script = format!("./pre-push {branch}");
        let output = start(shell(&script).current_dir(&self.folder))?;
        Ok(output.status.success())
    }

    pub fn all(&self, names: &[&str]) -> io::Result<Vec<ExitStatus>> {
        names
            .iter()
            .map(|name| Command::new(self.folder.join(name))) //?
            .map(|mut hook| hook.status()) //~
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_can_say_hello() -> io::Result<()> {
        let output = Command::new("sh").args(["-c", "echo hello"]).output()?;
        assert_eq!(output.stdout, start(&mut shell("echo hello"))?.stdout);
        Ok(())
    }
}
