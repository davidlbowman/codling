use std::future::Future;
use std::sync::Mutex;

pub trait Exchange {
    fn quote(&self, symbol: &str) -> impl Future<Output = Option<f64>>;
}

pub struct PriceFeed<E> {
    exchange: E,
    latest: Mutex<Vec<(String, f64)>>,
}

impl<E: Exchange> PriceFeed<E> {
    pub async fn refresh(&self, symbol: &str) {
        let mut latest = self.latest.lock().unwrap(); //<
        if let Some(price) = self.exchange.quote(symbol).await { //~
            latest.push((symbol.to_owned(), price));
        }
    }

    pub async fn refresh_quietly(&self, symbol: &str) {
        let Some(price) = self.exchange.quote(symbol).await else {
            return;
        };
        let mut latest = self.latest.lock().unwrap();
        latest.push((symbol.to_owned(), price));
    }

    pub async fn refresh_known(&self) {
        let symbols: Vec<String> = {
            let latest = self.latest.lock().unwrap();
            latest.iter().map(|(symbol, _)| symbol.clone()).collect()
        };
        for symbol in symbols {
            self.refresh_quietly(&symbol).await;
        }
    }
}
