use std::collections::HashMap;

pub struct Profile {
    pub name: String,
    pub city: Option<String>,
}

fn guess_city(name: &str) -> String {
    name.chars().rev().collect()
}

pub fn title(profile: &Profile) -> String {
    let city = profile.city.clone().unwrap_or(guess_city(&profile.name)); //~
    format!("{} from {city}", profile.name)
}

pub fn title_lazily(profile: &Profile) -> String {
    let city = profile.city.clone().unwrap_or_else(|| guess_city(&profile.name));
    format!("{} from {city}", profile.name)
}

pub fn lookup(profiles: &HashMap<u32, Profile>, id: u32) -> Result<&Profile, String> {
    profiles.get(&id).ok_or(format!("no profile {id}")) //~
}

pub fn visits(counts: &HashMap<u32, u64>, id: u32) -> u64 {
    counts.get(&id).copied().unwrap_or(0)
}
