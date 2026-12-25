use std::env;
use std::ffi::OsString;

pub struct Restore {
    name: &'static str,
    before: Option<OsString>,
}

pub fn set_all(pairs: &[(&'static str, &str)]) -> Vec<Restore> {
    pairs
        .iter()
        .map(|&(name, value)| {
            let before = env::var_os(name);
            unsafe { env::set_var(name, value) }; //~
            Restore { name, before }
        })
        .collect()
}

impl Drop for Restore {
    fn drop(&mut self) {
        match self.before.take() {
            Some(value) => unsafe { env::set_var(self.name, value) }, //~
            None => unsafe { env::remove_var(self.name) }, //~
        }
    }
}

pub fn is_ci() -> bool {
    env::var_os("CI").is_some_and(|value| value != "false")
}
