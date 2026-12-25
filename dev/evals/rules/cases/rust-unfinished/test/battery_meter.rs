#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battery {
    pub volts: f32,
    pub charging: bool,
}

#[cfg(not(any(unix, windows)))]
compile_error!("the battery can only be read on unix and windows");

impl Battery {
    pub fn percent(self) -> u8 {
        let share = (self.volts - 3.3) / (4.2 - 3.3);
        (share.clamp(0.0, 1.0) * 100.0) as u8
    }

    pub fn icon(self) -> &'static str {
        match self.percent() {
            _ if self.charging => "battery-charging",
            0..=10 => "battery-empty",
            11..=60 => "battery-half",
            61..=100 => "battery-full",
            more => unreachable!("percent stops at 100 and not at {more}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty() {
        let battery = Battery { volts: 3.0, charging: false };
        dbg!(battery);
        assert_eq!(battery.icon(), "battery-empty");
    }

    // TODO: also with a charger
    #[test]
    #[should_panic(expected = "not implemented")]
    fn swapped() {
        unimplemented!()
    }
}
