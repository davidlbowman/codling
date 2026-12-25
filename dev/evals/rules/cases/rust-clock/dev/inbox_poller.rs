// needs: tokio
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time;

pub struct Message(pub String);

async fn fetch_new(_mailbox: &str) -> Vec<Message> {
    Vec::new()
}

pub async fn poll(mailbox: String, out: mpsc::Sender<Message>) {
    let mut ticker = time::interval(Duration::from_secs(30)); //?
    loop {
        ticker.tick().await; //~
        for message in fetch_new(&mailbox).await {
            if out.send(message).await.is_err() {
                return;
            }
        }
    }
}

pub async fn next_or_nothing(inbox: &mut mpsc::Receiver<Message>) -> Option<Message> {
    time::timeout(Duration::from_secs(5), inbox.recv()).await.ok().flatten() //?
}

pub async fn drain_slowly(inbox: &mut mpsc::Receiver<Message>) -> usize {
    let mut seen = 0;
    while let Some(Message(body)) = inbox.recv().await {
        seen += body.len();
        time::sleep(Duration::from_millis(50)).await; //~
    }
    seen
}
