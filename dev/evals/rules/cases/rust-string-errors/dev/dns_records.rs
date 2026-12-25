use std::net::{AddrParseError, IpAddr};

#[derive(Debug, PartialEq, Eq)]
pub struct Record {
    pub host: String,
    pub address: IpAddr,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RecordError {
    Fields(usize),
    Address(AddrParseError),
}

impl From<AddrParseError> for RecordError {
    fn from(error: AddrParseError) -> Self {
        Self::Address(error)
    }
}

pub fn parse(line: &str) -> Result<Record, RecordError> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let [host, address] = fields[..] else { return Err(RecordError::Fields(fields.len())) };
    Ok(Record { host: host.to_owned(), address: address.parse()? })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(line: &str) -> Result<String, String> {
        parse(line).map(|r| r.address.to_string()).map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn reads_both_kinds() -> Result<(), String> {
        assert_eq!(address("a.example 10.0.0.1")?, "10.0.0.1");
        assert_eq!(address("b.example ::1")?, "::1");
        Ok(())
    }
}
