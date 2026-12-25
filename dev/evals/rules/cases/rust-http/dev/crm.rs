// in home
// needs: reqwest, serde
use reqwest::blocking::{Client, Response};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
pub struct Contact {
    pub email: String,
    pub company: Option<String>,
}

pub struct Crm {
    client: Client,
    token: String,
}

impl Crm {
    pub fn new(token: String) -> reqwest::Result<Self> {
        let client = Client::builder().timeout(Duration::from_secs(10)).build()?;
        Ok(Self { client, token })
    }

    pub fn save(&self, contact: &Contact) -> reqwest::Result<()> {
        self.client
            .put("https://crm.example.com/contacts")
            .bearer_auth(&self.token)
            .json(contact)
            .send()
            .and_then(Response::error_for_status)
            .map(drop)
    }
}
