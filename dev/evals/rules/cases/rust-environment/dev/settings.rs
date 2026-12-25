// in home
use std::env::{self, VarError};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Settings {
    pub database_url: String,
    pub timeout: Duration,
    pub verbose: bool,
}

fn optional(name: &str) -> Result<Option<String>, VarError> {
    match env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(e) => Err(e),
    }
}

impl Settings {
    pub fn read() -> Result<Self, VarError> {
        let seconds = optional("APP_TIMEOUT")?.and_then(|text| text.parse().ok());
        Ok(Self {
            database_url: env::var("DATABASE_URL")?,
            timeout: Duration::from_secs(seconds.unwrap_or(30)),
            verbose: env::var_os("APP_VERBOSE").is_some(),
        })
    }
}
