use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub struct Settings {
    pub values: HashMap<String, String>,
    pub motd: String,
    pub volume: u8,
}

fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        .collect()
}

pub fn load(directory: &Path) -> Settings {
    let text = fs::read_to_string(directory.join("kiosk.conf")).unwrap_or_default(); //~
    let motd = fs::read_to_string(directory.join("motd"))
        .unwrap_or_else(|error| format!("(no message: {error})"));
    let values = parse(&text);
    let volume = values.get("volume").map_or(50, |v| v.parse().unwrap_or(50)); //?
    Settings { values, motd, volume }
}

pub fn theme(settings: &Settings) -> &str {
    settings.values.get("theme").map(String::as_str).unwrap_or("light")
}
