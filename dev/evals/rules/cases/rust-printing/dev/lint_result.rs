use std::fmt;
use std::panic::Location;

#[derive(Debug)]
pub struct Finding {
    pub line: u32,
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Finding").field("line", &self.line).finish_non_exhaustive()
    }
}

/// Finds leftover `dbg!(...)` and `eprintln!(...)` calls in a script.
pub fn leftovers(code: &str) -> Vec<Finding> {
    let words = ["dbg!(", "eprintln!(", "print!("];
    (1..)
        .zip(code.lines())
        .filter(|(_, text)| !text.trim_start().starts_with("//"))
        .filter_map(|(line, text)| {
            let word = words.iter().find(|word| text.contains(**word))?;
            Some(Finding { line, message: format!("remove {word}...)") })
        })
        .collect()
}

#[track_caller]
pub fn here() -> String {
    let place = Location::caller();
    format!("{}:{}", place.file(), place.line())
}
