use std::collections::HashMap;

pub struct Response {
    pub status: u16,
    pub headers: HashMap<&'static str, String>,
}

#[derive(Clone, Default)]
pub struct Cors {
    allow_origin: Vec<String>,
    allow_credentials: bool,
}

impl Cors {
    pub fn allow_origin(mut self, origin: impl Into<String>) -> Self {
        self.allow_origin.push(origin.into());
        self
    }

    pub fn allow_credentials(mut self) -> Self {
        self.allow_credentials = true;
        self
    }

    // Browsers want exactly one origin here and not the whole list.
    pub fn apply(&self, origin: &str, response: &mut Response) {
        if self.allow_origin.iter().any(|known| known == origin) {
            response.headers.insert("access-control-allow-origin", origin.to_owned());
            response.headers.insert("allow", "GET, POST".to_owned());
        }
        if self.allow_credentials {
            response.headers.insert("access-control-allow-credentials", "true".to_owned());
        }
    }
}

#[must_use]
pub fn public() -> Cors {
    Cors::default().allow_origin("https://shop.example").allow_credentials()
}
