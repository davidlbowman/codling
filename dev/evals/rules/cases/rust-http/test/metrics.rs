use std::io;
use std::net::{ToSocketAddrs, UdpSocket};

pub struct Metrics<A> {
    socket: UdpSocket,
    server: A,
    prefix: &'static str,
}

impl<A: ToSocketAddrs> Metrics<A> {
    pub fn new(server: A, prefix: &'static str) -> io::Result<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")?; //?
        Ok(Self { socket, server, prefix })
    }

    fn line(&self, name: &str, value: u64, kind: &str) -> String {
        format!("{}.{name}:{value}|{kind}", self.prefix)
    }

    pub fn count(&self, name: &str) -> io::Result<usize> {
        self.socket.send_to(self.line(name, 1, "c").as_bytes(), &self.server) //~
    }

    pub fn timing(&self, name: &str, millis: u64) -> io::Result<usize> {
        let line = self.line(name, millis, "ms");
        self.socket //~
            .send_to(line.as_bytes(), &self.server)
    }
}
