// needs: minreq, attohttpc
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    Up,
    Slow,
    Down,
}

impl fmt::Display for Health {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Health::Up => "up",
            Health::Slow => "slow",
            Health::Down => "down",
        })
    }
}

pub fn website(url: &str) -> Health {
    match minreq::get(url).with_timeout(2).send() { //~
        Ok(answer) if answer.status_code < 500 => Health::Up,
        Ok(_) => Health::Down,
        Err(_) => Health::Slow,
    }
}

pub fn api(url: &str, key: &str) -> Health {
    let request = attohttpc::get(url).param("key", key); //?
    if request.send().is_ok_and(|answer| answer.is_success()) { Health::Up } else { Health::Down } //~
}

pub fn overall(parts: &[Health]) -> Health {
    if parts.contains(&Health::Down) {
        Health::Down
    } else if parts.contains(&Health::Slow) {
        Health::Slow
    } else {
        Health::Up
    }
}
