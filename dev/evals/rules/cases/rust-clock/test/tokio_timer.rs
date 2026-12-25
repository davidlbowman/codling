// in home
// needs: tokio
use std::future::Future;
use std::time::Duration;
use tokio::time::{Instant, sleep_until, timeout_at};

pub struct Deadline(Instant);

impl Deadline {
    pub fn after(length: Duration) -> Self {
        Self(Instant::now() + length)
    }

    pub fn passed(&self) -> bool {
        self.0.elapsed() > Duration::ZERO
    }

    pub async fn wait(&self) {
        sleep_until(self.0).await;
    }

    pub async fn limit<F: Future>(&self, work: F) -> Option<F::Output> {
        timeout_at(self.0, work).await.ok()
    }
}
