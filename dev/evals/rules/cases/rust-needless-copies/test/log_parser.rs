use std::str::FromStr;

pub struct Entry {
    pub level: String,
    pub code: u16,
}

pub struct Bad(pub String);

impl FromStr for Entry {
    type Err = Bad;

    fn from_str(line: &str) -> Result<Self, Bad> {
        let (level, code) = line.split_once(' ').ok_or_else(|| Bad(line.to_owned()))?;
        let code = String::from(code).parse().map_err(|_| Bad(line.to_owned()))?; //~
        Ok(Self { level: level.to_owned(), code })
    }
}

pub fn errors(text: &str) -> usize {
    text.to_owned() //~
        .lines()
        .filter_map(|line| line.parse::<Entry>().ok())
        .filter(|entry| entry.level == "ERROR".to_string()) //~
        .count()
}

pub fn codes(text: &str) -> Vec<u16> {
    text.lines()
        .flat_map(|line| line.parse::<Entry>())
        .map(|entry| entry.code)
        .collect()
}
