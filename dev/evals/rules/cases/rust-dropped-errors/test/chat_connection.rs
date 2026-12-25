use std::io::{self, BufRead, BufReader, Write};
use std::net::{Shutdown, TcpStream};
use std::time::Duration;

pub struct Connection {
    stream: TcpStream,
    nick: String,
}

impl Connection {
    pub fn join(host: &str, nick: &str) -> io::Result<Self> {
        let mut stream = TcpStream::connect(host)?;
        _ = stream.set_read_timeout(Some(Duration::from_secs(30))); //~
        writeln!(stream, "NICK {nick}")?;
        Ok(Self { stream, nick: nick.to_owned() })
    }

    pub fn next_line(&self) -> io::Result<String> {
        let mut line = String::new();
        BufReader::new(&self.stream).read_line(&mut line)?;
        Ok(line)
    }

    pub fn nick(&self) -> &str {
        &self.nick
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        _ = writeln!(self.stream, "QUIT"); //~
        // The other side may have hung up first, which is what we want anyway.
        _ = self.stream.shutdown(Shutdown::Both);
    }
}
