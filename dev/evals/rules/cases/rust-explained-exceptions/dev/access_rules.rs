use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum Verdict {
    Allow,
    Deny,
}

#[derive(Default)]
pub struct Firewall {
    rules: BTreeMap<u16, Verdict>,
}

impl Firewall {
    pub fn allow(&mut self, port: u16) -> &mut Self {
        self.rules.insert(port, Verdict::Allow);
        self
    }

    pub fn deny(&mut self, port: u16) -> &mut Self {
        self.rules.insert(port, Verdict::Deny);
        self
    }

    pub fn check(&self, port: u16) -> Verdict {
        self.rules.get(&port).copied().unwrap_or(Verdict::Deny)
    }

    pub fn explain(&self, port: u16) -> String {
        let unsafe_port = port < 1024;
        match self.check(port) {
            Verdict::Allow if unsafe_port => format!("#[allow({port})] is unsafe {{ }}"),
            Verdict::Allow => format!("allow({port})"),
            Verdict::Deny => format!("deny({port})"),
        }
    }
}
