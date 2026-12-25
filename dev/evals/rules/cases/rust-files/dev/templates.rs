use std::collections::HashMap;
use std::path::PathBuf;

mod disk {
    pub use std::fs::*;
    pub use std::io::Result;
}

pub mod templates {
    use super::disk::*;
    use super::{HashMap, PathBuf};

    pub struct Templates(HashMap<String, String>);

    impl Templates {
        pub fn load(paths: Vec<PathBuf>) -> Result<Self> {
            let names = paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>();
            let bodies = paths.iter().map(read_to_string).collect::<Result<Vec<_>>>()?; //~
            Ok(Self(names.into_iter().zip(bodies).collect()))
        }

        pub fn render(&self, name: &str, values: &[(&str, &str)]) -> Option<String> {
            let mut body = self.0.get(name)?.clone();
            for (key, value) in values {
                body = body.replace(&format!("{{{{{key}}}}}"), value);
            }
            Some(body)
        }
    }

    pub fn publish(page: &str, to: &PathBuf) -> Result<u64> {
        let backup = to.with_extension("bak");
        if to.exists() { //?
            copy(to, &backup)?; //~
        }
        write(to, page).map(|()| page.len() as u64) //~
    }
}
