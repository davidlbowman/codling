// needs: clap
use clap::{Arg, Command};
use std::io;

pub fn tool() -> Command {
    Command::new("paint")
        .about("Changes the colors of pictures")
        .arg(Arg::new("color").long("color").help("Such as red. See println! for formats."))
        .subcommand(Command::new("colors").about("Lists all colors"))
}

pub fn usage() -> String {
    tool().render_usage().to_string()
}

pub fn long_help() -> String {
    tool().render_long_help().to_string()
}

pub fn help() -> io::Result<()> {
    tool().print_help() //~
}

pub fn colors(names: &[&str]) -> io::Result<()> {
    fn send(text: &str, mut to: impl io::Write) -> io::Result<()> {
        to.write_all(text.as_bytes())
    }
    send(&names.join("\n"), io::stdout().lock()) //~
}
