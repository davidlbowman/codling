use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

pub struct Room {
    members: Mutex<Vec<(String, TcpStream)>>,
}

impl Room {
    pub fn ask_everyone(&self, question: &str) -> io::Result<Vec<String>> {
        let mut answers = Vec::new();
        let members = self.members.lock().unwrap(); //<
        for (name, stream) in members.iter() {
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line)?; //~
            answers.push(format!("{name}: {question} {line}"));
        }
        Ok(answers)
    }

    pub fn listen(self: Arc<Self>, stream: TcpStream) -> io::Result<()> {
        for line in BufReader::new(stream).lines() {
            let line = line?;
            let copies: Vec<TcpStream> = self
                .members
                .lock()
                .unwrap()
                .iter()
                .filter_map(|(_, stream)| stream.try_clone().ok())
                .collect();
            for mut copy in copies {
                writeln!(copy, "{line}")?;
            }
        }
        Ok(())
    }
}
