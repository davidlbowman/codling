use std::env;
use std::path::PathBuf;

const HELP: &str = "usage: resize [--width N] FILE...\n\nRESIZE_WIDTH has the same effect as --width.";

#[derive(Debug, Default)]
pub struct Options {
    pub width: Option<u32>,
    pub files: Vec<PathBuf>,
}

pub fn parse<I: Iterator<Item = String>>(mut arguments: I) -> Result<Options, String> {
    let mut options = Options::default();
    while let Some(argument) = arguments.next() {
        if argument == "--width" {
            let value = arguments.next().ok_or("--width needs a number")?;
            options.width = Some(value.parse().map_err(|_| format!("not a number: {value}"))?);
        } else if argument == "--help" {
            return Err(HELP.to_owned());
        } else {
            options.files.push(argument.into());
        }
    }
    Ok(options)
}

pub fn from_command_line() -> Result<Options, String> {
    let mut options = parse(env::args().skip(1))?;
    if let Ok(here) = env::current_dir() {
        for file in &mut options.files {
            *file = here.join(&*file);
        }
    }
    Ok(options)
}

pub fn program_suffix() -> &'static str {
    env::consts::EXE_SUFFIX
}
