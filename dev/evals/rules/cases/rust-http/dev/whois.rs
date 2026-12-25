use std::io::{self, Read, Write};
use std::net::TcpStream as Line;
use std::time::Duration;

pub struct Record {
    pub registrar: Option<String>,
    pub text: String,
}

pub fn parse(text: String) -> Record {
    let registrar = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("Registrar:"))
        .map(|name| name.trim().to_owned());
    Record { registrar, text }
}

pub fn look_up(server: &str, domain: &str) -> io::Result<Record> {
    let mut line = Line::connect((server, 43))?; //~
    line.set_read_timeout(Some(Duration::from_secs(5)))?;
    line.write_all(format!("{domain}\r\n").as_bytes())?; //?
    let mut text = String::new();
    line.read_to_string(&mut text)?; //?
    Ok(parse(text))
}

pub fn is_free(record: &Record) -> bool {
    record.registrar.is_none() && record.text.contains("No match")
}
