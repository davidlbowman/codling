// needs: tokio
use std::path::PathBuf;
use tokio::fs;
use tokio::sync::mpsc::Receiver;

pub enum Change {
    Written(PathBuf),
    Removed(PathBuf),
    Renamed { from: PathBuf, to: PathBuf },
}

pub struct Client {
    pub mirror: PathBuf,
}

impl Client {
    async fn apply(&self, change: Change) -> std::io::Result<()> {
        match change {
            Change::Written(path) => {
                let target = self.mirror.join(path.file_name().unwrap_or_default());
                fs::copy(&path, target).await.map(drop)
            }
            Change::Removed(path) => {
                fs::remove_file(self.mirror.join(path.file_name().unwrap_or_default())).await
            }
            Change::Renamed { from, to } => async move { //?
                let _ = (from, to);
                todo!("tell the server about it") //~
            }
            .await,
        }
    }

    pub async fn run(&self, mut changes: Receiver<Change>) {
        while let Some(change) = changes.recv().await {
            if let Err(error) = self.apply(change).await {
                eprintln!("sync: {error}");
            }
        }
    }
}
