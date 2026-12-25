use std::fmt::Write;

macro_rules! later {
    ($what:literal) => {
        todo!(concat!("later: ", $what)) //~
    };
}

#[derive(Debug)]
pub enum Packet<'a> {
    Data(&'a [u8]),
    Ack(u16),
    Unknown(u8),
}

pub fn decode(bytes: &[u8]) -> Option<Packet<'_>> {
    let (kind, rest) = bytes.split_first()?;
    Some(match kind {
        0 => Packet::Data(rest),
        1 => Packet::Ack(u16::from_be_bytes([*rest.first()?, *rest.get(1)?])),
        other => Packet::Unknown(*other),
    })
}

pub fn encode(packet: &Packet<'_>) -> Vec<u8> {
    match packet {
        Packet::Data(bytes) => [&[0], *bytes].concat(),
        Packet::Ack(number) => {
            let [high, low] = number.to_be_bytes();
            vec![1, high, low]
        }
        Packet::Unknown(_) => later!("unknown packets"), //?
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        write!(out, "{byte:02x}").expect("writing to a string cannot fail");
        out
    })
}
