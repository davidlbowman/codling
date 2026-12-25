// needs: tokio
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

pub struct Tick {
    pub symbol: String,
    pub cents: i64,
}

pub async fn follow(address: String, ticks: mpsc::Sender<Tick>) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(&address).await?;
    stream.write_all(b"SUBSCRIBE *\n").await?;
    let mut lines = BufReader::new(stream).lines();
    while let Some(line) = lines.next_line().await? {
        let Some((symbol, cents)) = line.split_once(' ') else {
            eprintln!("{address}: strange line {line:?}");
            continue;
        };
        match cents.parse() {
            Ok(cents) => {
                let _ = ticks.send(Tick { symbol: symbol.to_owned(), cents }).await; //~
            }
            Err(error) => eprintln!("{address}: bad price {cents:?}: {error}"),
        }
    }
    Ok(())
}

pub fn start(address: String, ticks: mpsc::Sender<Tick>) {
    tokio::spawn(async move {
        loop {
            follow(address.clone(), ticks.clone()).await.ok(); //~
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    });
}
