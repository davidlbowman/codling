#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Postcode(String);

#[derive(Debug, PartialEq, Eq)]
pub enum BadPostcode {
    Length(usize),
    Letter(char),
}

impl Postcode {
    pub fn parse(text: &str) -> Result<Self, BadPostcode> {
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if let Some(letter) = compact.chars().find(|c| !c.is_ascii_digit()) {
            return Err(BadPostcode::Letter(letter));
        }
        match compact.len() {
            5 => Ok(Self(compact)),
            length => Err(BadPostcode::Length(length)),
        }
    }

    pub fn region(&self) -> char {
        self.0.chars().next().expect("parse only accepts five digits")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_spaces() {
        assert_eq!(Postcode::parse("10 115").unwrap().region(), '1');
    }

    #[test]
    fn refuses_letters() {
        assert_eq!(Postcode::parse("1011x").unwrap_err(), BadPostcode::Letter('x'));
        assert_eq!(Postcode::parse("101").err().unwrap(), BadPostcode::Length(3));
    }
}
