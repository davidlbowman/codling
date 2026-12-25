use std::io::{self, Write};
use std::net::TcpStream;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

pub struct Metrics {
    lines: Mutex<Vec<String>>,
}

impl Metrics {
    pub fn record(&self, name: &str, value: f64) {
        self.lines.lock().unwrap().push(format!("{name}:{value}|g"));
    }

    pub fn run(&self, server: &str) -> io::Result<()> {
        loop {
            let batch = std::mem::take(&mut *self.lines.lock().unwrap());
            if !batch.is_empty() {
                TcpStream::connect(server)?.write_all(batch.join("\n").as_bytes())?;
            }
            thread::sleep(Duration::from_secs(10));
        }
    }

    pub fn flush_with_retry(&self, server: &str) -> io::Result<()> {
        let mut lines = self.lines.lock().unwrap();
        let batch = lines.join("\n");
        lines.clear();
        drop(lines);
        for wait in [1, 5, 25] {
            if let Ok(mut stream) = TcpStream::connect(server) {
                return stream.write_all(batch.as_bytes());
            }
            thread::sleep(Duration::from_secs(wait));
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}
