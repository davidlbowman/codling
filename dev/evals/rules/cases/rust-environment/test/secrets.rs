// in home
use std::env::{var, vars};
use std::fmt;

pub struct Secret(String);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

impl Secret {
    pub fn named(name: &str) -> Option<Self> {
        var(name).ok().filter(|value| !value.is_empty()).map(Self)
    }

    pub fn reveal(&self) -> &str {
        &self.0
    }
}

pub fn all_with_prefix(prefix: &str) -> Vec<(String, Secret)> {
    vars()
        .filter(|(name, _)| name.starts_with(prefix))
        .map(|(name, value)| (name, Secret(value)))
        .collect()
}
