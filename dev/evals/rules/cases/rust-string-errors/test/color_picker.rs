use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BadColor(Box<str>);

impl fmt::Display for BadColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is not a color like #aabbcc", self.0)
    }
}

impl Error for BadColor {}

impl TryFrom<&str> for Color {
    type Error = BadColor;

    fn try_from(text: &str) -> Result<Self, BadColor> {
        let bad = || BadColor(text.into());
        let digits = text.strip_prefix('#').filter(|d| d.len() == 6).ok_or_else(bad)?;
        let all = u32::from_str_radix(digits, 16).map_err(|_| bad())?;
        let [_, red, green, blue] = all.to_be_bytes();
        Ok(Self { red, green, blue })
    }
}

pub fn name(color: Color) -> Result<&'static str, Color> {
    match color {
        Color { red: 255, green: 0, blue: 0 } => Ok("red"),
        Color { red: 0, green: 0, blue: 0 } => Ok("black"),
        other => Err(other),
    }
}
