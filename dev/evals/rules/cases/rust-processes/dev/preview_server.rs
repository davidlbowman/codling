// needs: tokio
use std::io;
use tokio::process::{Child, Command};
use tokio::time::{Duration, timeout};

pub struct Preview {
    server: Child,
    pub port: u16,
}

impl Preview {
    pub async fn start(folder: &str, port: u16) -> io::Result<Self> {
        let server = Command::new("python3") //~
            .args(["-m", "http.server", &port.to_string()])
            .current_dir(folder)
            .kill_on_drop(true)
            .spawn()?;
        Ok(Self { server, port })
    }

    pub fn url(&self) -> String {
        format!("http://localhost:{}", self.port)
    }

    pub async fn stop(mut self) -> io::Result<()> {
        self.server.start_kill()?;
        match timeout(Duration::from_secs(2), self.server.wait()).await {
            Ok(status) => status.map(drop),
            Err(_) => self.server.kill().await,
        }
    }
}

pub async fn open(preview: &Preview) -> bool {
    let browser = async { Command::new("xdg-open").arg(preview.url()).status().await }; //~
    browser.await.is_ok_and(|status| status.success())
}
