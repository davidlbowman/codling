// needs: csv, serde
use csv::{Reader, ReaderBuilder, Writer};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Member {
    pub name: String,
    pub city: String,
    pub since: u16,
}

pub fn from_text(text: &str) -> csv::Result<Vec<Member>> {
    Reader::from_reader(text.as_bytes()).deserialize().collect()
}

pub fn from_export(path: &str) -> csv::Result<Vec<Member>> {
    ReaderBuilder::new() //~
        .delimiter(b';')
        .from_path(path)?
        .into_deserialize()
        .collect()
}

pub fn write_oldest(members: &[Member], path: &str) -> csv::Result<()> {
    let mut out = Writer::from_path(path)?; //~
    for member in members.iter().filter(|member| member.since < 2000) {
        out.serialize(member)?; //?
    }
    Ok(out.flush()?) //?
}
