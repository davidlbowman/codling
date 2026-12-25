// needs: envy, serde
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Limits {
    pub max_depth: u8,
    pub max_pages: u32,
    pub user_agent: String,
}

impl Default for Limits {
    fn default() -> Self {
        Self { max_depth: 3, max_pages: 500, user_agent: "crawler".to_owned() }
    }
}

pub fn limits() -> Limits {
    envy::prefixed("CRAWLER_").from_env().unwrap_or_default() //~
}

pub fn limits_from(pairs: &[(&str, &str)]) -> Result<Limits, envy::Error> {
    envy::from_iter(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())))
}

pub fn may_visit(limits: &Limits, depth: u8, visited: u32) -> bool {
    depth <= limits.max_depth && visited < limits.max_pages
}
