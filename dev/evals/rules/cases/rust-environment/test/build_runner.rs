use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

pub struct Build<'a> {
    pub directory: &'a Path,
    pub release: bool,
    pub env: BTreeMap<String, String>,
}

impl Build<'_> {
    pub fn command(&self) -> Command {
        let mut command = Command::new("make");
        command
            .current_dir(self.directory)
            .env_clear()
            .env("LANG", "C")
            .env("CI", "true")
            .envs(&self.env)
            .stdin(Stdio::null());
        if self.release {
            command.env("PROFILE", "release");
        }
        command
    }

    pub fn var(&self, name: &str) -> Option<&str> {
        self.env.get(name).map(String::as_str)
    }
}

pub fn explain(build: &Build<'_>) -> String {
    let set: Vec<String> = build.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
    format!("env {} make", set.join(" "))
}
