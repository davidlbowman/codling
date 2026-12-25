use std::io::Write;
use std::net::TcpStream;

pub struct Subscriber {
    pub address: String,
    pub active: bool,
}

pub struct Report {
    pub sent: usize,
}

fn deliver(host: &str, address: &str, body: &str) -> std::io::Result<()> {
    let mut stream = TcpStream::connect(host)?;
    write!(stream, "RCPT TO:<{address}>\r\n")?;
    stream.write_all(body.as_bytes())?;
    stream.flush()
}

pub fn send_all(host: &str, body: &str, subscribers: &[Subscriber]) -> Report {
    let mut sent = 0;
    for subscriber in subscribers.iter().filter(|s| s.active) {
        match deliver(host, &subscriber.address, body) {
            Ok(()) => sent += 1,
            Err(_) => {} //~
        }
    }
    Report { sent }
}

pub fn send_one(host: &str, body: &str, subscriber: &Subscriber) {
    if let Err(error) = deliver(host, &subscriber.address, body) {
        eprintln!("could not reach {}: {error}", subscriber.address);
    }
}
