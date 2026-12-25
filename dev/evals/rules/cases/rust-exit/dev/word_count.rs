use std::fmt;
use std::process::ExitCode;

#[derive(Debug)]
pub enum Failure {
    NoWords,
    TooMany(usize),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::NoWords => f.write_str("there are no words"),
            Failure::TooMany(count) => write!(f, "{count} words are too many"),
        }
    }
}

impl From<Failure> for ExitCode {
    fn from(failure: Failure) -> Self {
        match failure {
            Failure::NoWords => ExitCode::FAILURE,
            Failure::TooMany(_) => ExitCode::from(3),
        }
    }
}

pub fn count(text: &str, limit: usize) -> Result<usize, Failure> {
    match text.split_whitespace().count() {
        0 => Err(Failure::NoWords),
        count if count > limit => Err(Failure::TooMany(count)),
        count => Ok(count),
    }
}

/// Has the same codes as the old version, which used `process::exit`.
pub fn main() -> ExitCode {
    let text = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    match count(&text, 10_000) {
        Ok(count) => {
            println!("{count}");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("{failure}");
            failure.into()
        }
    }
}
