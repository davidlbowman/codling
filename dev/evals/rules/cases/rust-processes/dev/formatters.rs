mod sys {
    pub use std::io::*;
    pub use std::process::*;
}

pub mod format {
    use super::sys::*;

    macro_rules! tool {
        ($program:literal $($argument:expr)*) => {
            Command::new($program)$(.arg($argument))*.status() //~
        };
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Language {
        Rust,
        Go,
        Python,
    }

    pub fn language(path: &str) -> Option<Language> {
        match path.rsplit_once('.')?.1 {
            "rs" => Some(Language::Rust),
            "go" => Some(Language::Go),
            "py" => Some(Language::Python),
            _ => None,
        }
    }

    pub fn format(path: &str) -> Result<bool> {
        let status: ExitStatus = match language(path) {
            Some(Language::Rust) => tool!("rustfmt" "--edition" "2024" path)?, //?
            Some(Language::Go) => tool!("gofmt" "-w" path)?, //?
            Some(Language::Python) => tool!("black" "--quiet" path)?, //?
            None => return Ok(false),
        };
        Ok(status.success())
    }
}
