use std::io::{self, Write};
use std::string::FromUtf8Error;

pub struct Ticket {
    pub id: u32,
    pub subject: Vec<u8>,
}

#[derive(Debug)]
pub enum ExportError {
    Subject { id: u32, source: FromUtf8Error },
    Write(io::Error),
}

impl From<io::Error> for ExportError {
    fn from(error: io::Error) -> Self {
        Self::Write(error)
    }
}

fn subject(ticket: &Ticket) -> Result<String, ExportError> {
    String::from_utf8(ticket.subject.clone())
        .map_err(|source| ExportError::Subject { id: ticket.id, source })
}

pub fn export(tickets: &[Ticket], mut out: impl Write) -> Result<usize, ExportError> {
    for ticket in tickets {
        writeln!(out, "{};{}", ticket.id, subject(ticket)?)?;
    }
    Ok(tickets.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exported(tickets: &[Ticket]) -> Result<String, &'static str> {
        let mut out = Vec::new();
        export(tickets, &mut out).map_err(|_| "export")?;
        String::from_utf8(out).map_err(|_| "utf8")
    }

    #[test]
    fn one_line_for_each_ticket() {
        let ticket = Ticket { id: 4, subject: b"Lamp broken".to_vec() };
        assert_eq!(exported(&[ticket]), Ok("4;Lamp broken\n".to_owned()));
    }
}
