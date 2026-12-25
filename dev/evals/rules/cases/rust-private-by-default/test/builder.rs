// in public
pub struct Request {
    url: String,
    retries: u8,
}

mod state {
    pub struct RequestBuilder {
        pub(super) url: String,
        pub(super) retries: u8,
    }

    impl RequestBuilder {
        pub fn retries(mut self, retries: u8) -> Self {
            self.retries = retries;
            self
        }

        pub fn build(self) -> super::Request {
            super::Request { url: self.url, retries: clamp(self.retries) }
        }
    }

    pub fn clamp(retries: u8) -> u8 { //~
        retries.min(10)
    }
}

impl Request {
    pub fn to(url: &str) -> state::RequestBuilder {
        state::RequestBuilder { url: url.to_owned(), retries: 0 }
    }

    pub fn describe(&self) -> String {
        format!("{} ({} retries)", self.url, self.retries)
    }
}
