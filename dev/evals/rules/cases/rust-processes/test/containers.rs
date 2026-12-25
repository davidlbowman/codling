// in home
// needs: tokio
use std::io;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

pub struct Container {
    id: String,
}

impl Container {
    pub async fn start(image: &str) -> io::Result<Self> {
        let output = Command::new("docker").args(["run", "--detach", image]).output().await?;
        let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if id.is_empty() { Err(io::ErrorKind::NotFound.into()) } else { Ok(Self { id }) }
    }

    pub async fn wait_for(&self, message: &str) -> io::Result<bool> {
        let mut logs = Command::new("docker")
            .args(["logs", "--follow", &self.id])
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let Some(stdout) = logs.stdout.take() else {
            return Ok(false);
        };
        let mut lines = BufReader::new(stdout).lines();
        while let Some(line) = lines.next_line().await? {
            if line.contains(message) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
