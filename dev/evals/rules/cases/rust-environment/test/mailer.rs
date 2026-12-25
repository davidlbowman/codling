// needs: dotenvy
use dotenvy::{dotenv, var};

pub struct Mailer {
    host: String,
    user: String,
    password: String,
}

impl Mailer {
    pub fn configure() -> Result<Self, dotenvy::Error> {
        dotenv().ok(); //?
        Ok(Self {
            host: var("SMTP_HOST")?, //~
            user: var("SMTP_USER")?, //~
            password: var("SMTP_PASSWORD")?, //~
        })
    }

    pub fn login(&self) -> String {
        format!("AUTH PLAIN {}:{}", self.user, self.password)
    }

    pub fn greeting(&self) -> String {
        format!("EHLO {}", self.host)
    }
}
