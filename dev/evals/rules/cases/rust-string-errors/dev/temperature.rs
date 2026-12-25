#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(pub f64);

pub fn parse(text: &str) -> Result<Celsius, String> { //~
    let number = text.trim().trim_end_matches("°C").trim();
    let value: f64 = number.parse().map_err(|e| format!("{number:?}: {e}"))?; //?
    if value < -273.15 {
        return Err(format!("{value} is below absolute zero")); //?
    }
    Ok(Celsius(value))
}

pub fn label(temperature: Celsius) -> Result<String, std::fmt::Error> {
    use std::fmt::Write;
    let mut text = String::new();
    write!(text, "{:.1} °C", temperature.0)?;
    Ok(text)
}

pub fn warmest(all: &[Celsius]) -> Option<Celsius> {
    all.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0))
}
