use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Gram,
    Ounce,
}

impl FromStr for Unit {
    type Err = String; //~

    fn from_str(text: &str) -> Result<Self, Self::Err> { //?
        match text {
            "g" => Ok(Self::Gram),
            "oz" => Ok(Self::Ounce),
            other => Err(format!("unknown unit {other}")), //?
        }
    }
}

pub struct Weight(pub u32);

#[derive(Debug, PartialEq, Eq)]
pub struct Negative(pub i64);

impl TryFrom<i64> for Weight {
    type Error = Negative;

    fn try_from(grams: i64) -> Result<Self, Self::Error> {
        u32::try_from(grams).map(Self).map_err(|_| Negative(grams))
    }
}

pub fn convert(value: f64, from: Unit, to: Unit) -> f64 {
    match (from, to) {
        (Unit::Gram, Unit::Ounce) => value / 28.349_523,
        (Unit::Ounce, Unit::Gram) => value * 28.349_523,
        _ => value,
    }
}
