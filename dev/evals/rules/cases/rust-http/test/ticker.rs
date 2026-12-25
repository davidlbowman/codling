// needs: tokio-tungstenite, futures
use futures::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async as dial;
use tokio_tungstenite::tungstenite::{Error, Message};

#[derive(Debug, Clone, PartialEq)]
pub struct Price {
    pub symbol: String,
    pub value: f64,
}

pub fn parse(text: &str) -> Option<Price> {
    let (symbol, value) = text.split_once(' ')?;
    Some(Price { symbol: symbol.to_owned(), value: value.parse().ok()? })
}

pub async fn follow(symbol: &str, mut seen: impl FnMut(Price)) -> Result<(), Error> {
    let (mut stream, _) = dial("ws://prices.example.com/live").await?; //~
    stream.send(Message::text(format!("subscribe {symbol}"))).await?; //?
    while let Some(message) = stream.next().await { //?
        if let Message::Text(text) = message? {
            parse(&text).into_iter().for_each(&mut seen);
        }
    }
    Ok(())
}
