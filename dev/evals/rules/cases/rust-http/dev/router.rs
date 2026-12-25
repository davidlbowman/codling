use std::collections::BTreeMap;

pub struct Response {
    pub status: u16,
    pub body: String,
}

type Handler = Box<dyn Fn(&str) -> Response>;

#[derive(Default)]
pub struct Client {
    routes: BTreeMap<String, Handler>,
}

/// Has the same methods as `reqwest::Client`.
impl Client {
    pub fn route(mut self, path: &str, handler: impl Fn(&str) -> Response + 'static) -> Self {
        self.routes.insert(path.to_owned(), Box::new(handler));
        self
    }

    pub fn get(&self, url: &str) -> Request<'_> {
        Request { client: self, url: url.to_owned() }
    }
}

pub struct Request<'a> {
    client: &'a Client,
    url: String,
}

impl Request<'_> {
    pub fn send(self) -> Response {
        match self.client.routes.get(&self.url) {
            Some(handler) => handler(&self.url),
            None => Response { status: 404, body: String::new() },
        }
    }
}

pub fn hello() -> u16 {
    let client = Client::default().route("/hello", |_| Response { status: 200, body: "hi".into() });
    client.get("/hello").send().status
}
