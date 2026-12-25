// needs: ureq
use std::collections::HashMap;
use ureq::Agent;

#[derive(Default)]
pub struct Rates {
    known: HashMap<String, f64>,
}

impl Rates {
    pub fn parse(text: &str) -> Self {
        let known = text
            .lines()
            .filter_map(|line| {
                let (currency, rate) = line.split_once('=')?;
                Some((currency.to_owned(), rate.parse().ok()?))
            })
            .collect();
        Self { known }
    }

    pub fn get(&self, currency: &str) -> Option<f64> {
        self.known.get(currency).copied()
    }
}

pub fn fetch(agent: &Agent) -> Result<Rates, ureq::Error> {
    let text = agent //~
        .get("https://rates.example.com/today.txt")
        .header("Accept", "text/plain")
        .call()?
        .body_mut()
        .read_to_string()?;
    Ok(Rates::parse(&text))
}

pub fn report(problem: &str) -> Result<u16, ureq::Error> {
    ureq::post("https://errors.example.com").send(problem).map(|answer| answer.status().as_u16()) //~
}
