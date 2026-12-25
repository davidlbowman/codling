use std::collections::BTreeMap;
use std::sync::OnceLock;

static RATES: OnceLock<BTreeMap<&'static str, f64>> = OnceLock::new();

pub fn install(rates: BTreeMap<&'static str, f64>) {
    RATES.set(rates).unwrap(); //~
}

pub fn convert(amount: f64, from: &str, to: &str) -> Option<f64> {
    let rates = RATES.get().unwrap(); //~
    Some(amount / rates.get(from)? * rates.get(to)?)
}

pub fn strongest() -> &'static str {
    let rates = RATES.get().expect("install runs before anything else in main");
    rates
        .iter()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map(|(name, _)| *name)
        .unwrap_or_default()
}

pub fn symbol(currency: &str) -> char {
    match currency {
        "EUR" => '€',
        "GBP" => '£',
        "USD" => '$',
        _ => char::from_u32(0xa4).unwrap(), //~
    }
}
