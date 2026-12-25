// needs: reqwest
use reqwest::blocking as web;

macro_rules! fetch {
    ($client:expr, $($part:expr),+) => {
        $client.get([$($part),+].join("/")).send().and_then(|answer| answer.text()) //~
    };
}

pub struct Translations {
    client: web::Client,
    server: String,
}

impl Translations {
    pub fn page(&self, language: &str, page: &str) -> reqwest::Result<String> {
        let text = fetch!(self.client, self.server.as_str(), language, page)?; //?
        Ok(tidy(&text))
    }

    pub fn first_available(&self, languages: &[&str]) -> Option<String> {
        languages
            .iter()
            .map(|language| format!("{}/{language}", self.server))
            .find_map(|url| web::get(url).ok()?.text().ok()) //~
    }
}

pub fn tidy(text: &str) -> String {
    text.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n")
}
