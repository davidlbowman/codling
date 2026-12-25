use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};

pub struct Server {
    listener: TcpListener,
}

fn answer(line: &str) -> String {
    match line.trim() {
        "PING" => "PONG".to_owned(),
        other => other.chars().rev().collect(),
    }
}

/// Talks to somebody who connected to us.
fn serve(caller: TcpStream) -> io::Result<()> {
    let mut out = caller.try_clone()?;
    for line in BufReader::new(caller).lines() {
        writeln!(out, "{}", answer(&line?))?;
    }
    Ok(())
}

impl Server {
    pub fn listen(port: u16) -> io::Result<Self> {
        TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], port))).map(|listener| Self { listener })
    }

    pub fn run(&self) -> io::Result<()> {
        for caller in self.listener.incoming() {
            serve(caller?)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() -> io::Result<()> {
        let server = Server::listen(0)?;
        let mut caller = TcpStream::connect(server.listener.local_addr()?)?;
        caller.write_all(b"PING\n")?;
        assert_eq!(answer("PING"), "PONG");
        Ok(())
    }
}
