// needs: reqwest, serde
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Forecast {
    pub city: String,
    pub celsius: f32,
}

pub struct Weather {
    client: Client,
    base: String,
}

impl Weather {
    pub fn new(base: &str) -> Self {
        Self { client: Client::new(), base: base.trim_end_matches('/').to_owned() } //?
    }

    pub async fn forecast(&self, city: &str) -> reqwest::Result<Forecast> {
        self.client //~
            .get(format!("{}/forecast/{city}", self.base))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}

pub async fn is_up(base: &str) -> bool {
    reqwest::get(base).await.is_ok_and(|answer| answer.status().is_success()) //~
}

pub fn advice(forecast: &Forecast) -> &'static str {
    if forecast.celsius < 5.0 { "take a coat" } else { "enjoy" }
}
