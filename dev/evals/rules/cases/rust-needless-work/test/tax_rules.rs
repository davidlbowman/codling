use std::rc::Rc;

pub struct Country {
    pub code: &'static str,
    pub rates: Rc<[f64]>,
}

/// Has its own `unwrap_or`, which does not work anything out.
pub struct Rate(Option<f64>);

impl Rate {
    pub const fn unwrap_or(self, other: f64) -> f64 {
        match self.0 {
            Some(rate) => rate,
            None => other,
        }
    }

    pub fn collect(&self) -> f64 {
        self.0.unwrap_or_default()
    }
}

const STANDARD: f64 = 0.21;

pub fn rate(country: &Country, year: usize) -> f64 {
    Rate(country.rates.get(year).copied()).unwrap_or(STANDARD)
}

pub fn owed(country: &Country, year: usize, cents: i64) -> i64 {
    let owed = cents as f64 * rate(country, year);
    let rounded = owed.round() as i64;
    if country.code == "CH" { rounded / 5 * 5 } else { rounded }
}
