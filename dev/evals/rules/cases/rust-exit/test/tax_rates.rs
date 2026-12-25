#[derive(Debug, Clone, Copy)]
pub enum Country {
    Denmark,
    Germany,
    Estonia,
}

impl Country {
    pub fn from_code(code: &str) -> Self {
        match code {
            "DK" => Country::Denmark,
            "DE" => Country::Germany,
            "EE" => Country::Estonia,
            other => panic!("unknown country {other}"), //?
        }
    }

    pub fn percent(self) -> u32 {
        match self {
            Country::Denmark => 25,
            Country::Germany => 19,
            Country::Estonia => 24,
        }
    }
}

pub fn gross(net: u32, country: Country) -> u32 {
    let tax = net.checked_mul(country.percent()).expect("prices are far below the limit") / 100; //?
    net + tax
}

pub fn quit_if_free(cents: u32) -> u32 {
    use std::process as system;
    if cents == 0 {
        system::exit(0); //~
    }
    cents
}
