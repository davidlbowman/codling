// needs: tokio
use std::io;
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub struct Download {
    task: JoinHandle<io::Result<u64>>,
    stop: watch::Sender<bool>,
}

impl Download {
    pub fn start(size: u64) -> Self {
        let (stop, mut stopped) = watch::channel(false);
        let task = tokio::spawn(async move {
            tokio::select! {
                _ = stopped.changed() => Err(io::ErrorKind::Interrupted.into()),
                () = tokio::task::yield_now() => Ok(size),
            }
        });
        Self { task, stop }
    }

    pub fn exit(&self) -> bool {
        self.stop.send(true).is_ok()
    }

    pub fn abort(&self) {
        self.task.abort();
    }

    pub async fn finish(self) -> io::Result<u64> {
        match self.task.await {
            Ok(result) => result,
            Err(e) if e.is_cancelled() => Ok(0),
            Err(e) => Err(io::Error::other(e)),
        }
    }
}
