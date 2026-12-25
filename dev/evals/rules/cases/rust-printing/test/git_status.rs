// needs: anstream, termcolor
use anstream::println;
use std::io::{self, Write};
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Added,
    Changed,
    Deleted,
}

impl State {
    pub fn letter(self) -> char {
        match self {
            State::Added => 'A',
            State::Changed => 'M',
            State::Deleted => 'D',
        }
    }
}

pub fn list(files: &[(State, &str)]) {
    for (state, path) in files {
        println!("\x1b[1m{}\x1b[0m {path}", state.letter()); //~
    }
}

pub fn list_deleted(files: &[(State, &str)]) -> io::Result<()> {
    let mut screen = StandardStream::stderr(ColorChoice::Auto); //?
    screen.set_color(ColorSpec::new().set_fg(Some(Color::Red)))?; //?
    for (_, path) in files.iter().filter(|(state, _)| *state == State::Deleted) {
        writeln!(screen, "{path}")?; //~
    }
    screen.reset() //?
}
