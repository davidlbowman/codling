use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

pub struct Config {
    pub listen: SocketAddr,
    pub workers: usize,
    pub secret: String,
}

#[derive(Debug)]
pub enum ConfigError {
    MissingSecret,
    BadPort(String),
}

impl Config {
    pub fn load() -> Result<Self, ConfigError> {
        let port = match env::var("PORT") { //~
            Ok(text) => text.parse().map_err(|_| ConfigError::BadPort(text))?,
            Err(_) => 8080,
        };
        let workers = env::var("WORKERS") //~
            .ok()
            .and_then(|count| count.parse().ok())
            .unwrap_or(4);
        let secret = env::var("SESSION_SECRET").map_err(|_| ConfigError::MissingSecret)?; //~
        Ok(Self { listen: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port), workers, secret })
    }

    pub fn describe(&self) -> String {
        format!("{} with {} workers", self.listen, self.workers)
    }
}
