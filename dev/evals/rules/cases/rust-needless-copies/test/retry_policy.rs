use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Request {
    pub url: String,
    pub body: Vec<u8>,
}

pub fn send_with_retries<E>(
    request: Request,
    waits: &[Duration],
    send: impl Fn(Request) -> Result<u16, E>,
) -> Result<u16, E> {
    for wait in waits.iter().cloned() {
        if let Ok(status) = send(request.clone()) {
            return Ok(status);
        }
        thread::sleep(wait);
    }
    send(request)
}

pub fn send_in_background(request: &Request, send: fn(Request)) -> thread::JoinHandle<()> {
    let request = request.clone();
    thread::spawn(move || send(request))
}

pub fn hosts(requests: &[Request]) -> Vec<String> {
    let host = |request: &Request| request.url.split('/').nth(2).map(str::to_owned);
    requests.iter().filter_map(host).collect()
}
