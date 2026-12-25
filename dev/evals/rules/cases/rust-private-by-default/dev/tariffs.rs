// in public
use std::fmt;

pub const VAT: f64 = 0.21;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tariff {
    Day,
    Night,
}

pub trait Priced {
    fn price(&self) -> f64;
}

impl Priced for Tariff {
    fn price(&self) -> f64 {
        base(*self) * (1.0 + VAT)
    }
}

impl fmt::Display for Tariff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.3}", self.price())
    }
}

pub struct Usage {
    pub tariff: Tariff,
    pub hours: f64,
}

fn base(tariff: Tariff) -> f64 {
    match tariff {
        Tariff::Day => 0.31,
        Tariff::Night => 0.24,
    }
}
