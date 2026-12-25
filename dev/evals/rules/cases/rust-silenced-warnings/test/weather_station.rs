#[derive(Debug)]
pub struct Reading {
    pub celsius: f64,
    pub pascal: f64,
}

pub trait Station {
    #[allow(unused_variables)] //~
    fn calibrate(&mut self, offset: f64) {}

    fn read(&mut self) -> Option<Reading>;
}

pub struct Roof {
    offset: f64,
    raw: Vec<(f64, f64)>,
}

impl Station for Roof {
    fn calibrate(&mut self, offset: f64) {
        self.offset = offset;
    }

    fn read(&mut self) -> Option<Reading> {
        let (celsius, pascal) = self.raw.pop()?;
        Some(Reading { celsius: celsius + self.offset, pascal })
    }
}

pub fn altitude(reading: &Reading) -> f64 {
    #[allow( //~
        clippy::suboptimal_flops,
        clippy::excessive_precision,
        reason = "copied digit by digit from the standard atmosphere"
    )]
    let metres = 44_330.769_230_769 * (1.0 - (reading.pascal / 101_325.0).powf(0.190_263_1));
    metres
}
