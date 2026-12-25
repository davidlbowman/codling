// in public
mod parse {
    pub(super) fn minutes(text: &str) -> Option<u16> {
        let (hours, minutes) = text.split_once(':')?;
        Some(hours.parse::<u16>().ok()? * 60 + minutes.parse::<u16>().ok()?)
    }
}

mod error {
    #[derive(Debug)]
    pub struct BadTime {
        pub text: String,
    }

    impl BadTime {
        pub fn hint(&self) -> String {
            format!("{} is not like 12:30", self.text)
        }
    }
}

pub struct Departure {
    minutes: u16,
}

impl Departure {
    pub fn at(text: &str) -> Result<Self, error::BadTime> {
        match parse::minutes(text) {
            Some(minutes) => Ok(Self { minutes }),
            None => Err(error::BadTime { text: text.to_owned() }),
        }
    }

    pub fn is_before(&self, other: &Self) -> bool {
        self.minutes < other.minutes
    }
}
