// needs: getrandom
use std::fmt::Write;
use std::time::{Duration, SystemTime};

pub struct Reset {
    pub token: String,
    pub until: SystemTime,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").expect("a string never fails");
        text
    })
}

pub fn start(now: SystemTime) -> Result<Reset, getrandom::Error> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes)?; //~
    Ok(Reset { token: hex(&bytes), until: now + Duration::from_secs(900) })
}

pub fn short_code() -> Result<u32, getrandom::Error> {
    Ok(getrandom::u32()? % 1_000_000) //~
}

pub fn is_valid(reset: &Reset, token: &str, now: SystemTime) -> bool {
    reset.token == token && now < reset.until
}
