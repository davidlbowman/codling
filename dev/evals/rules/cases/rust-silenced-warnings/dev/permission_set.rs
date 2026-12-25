use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct Permissions {
    allow: BTreeSet<String>,
    deny: BTreeSet<String>,
}

impl Permissions {
    pub fn allow(mut self, action: &str) -> Self {
        self.allow.insert(action.to_owned());
        self
    }

    pub fn deny(mut self, action: &str) -> Self {
        self.deny.insert(action.to_owned());
        self
    }

    pub fn allows(&self, action: &str) -> bool {
        !self.deny.contains(action) && self.allow.contains(action)
    }
}

pub fn editor() -> Permissions {
    Permissions::default().allow("read").allow("write").deny("publish")
}

/// Turns the set into a header, as in `allow(read, write)`.
pub fn header(set: &Permissions) -> String {
    let actions: Vec<&str> = set.allow.iter().map(String::as_str).collect();
    format!("allow({})", actions.join(", "))
}
