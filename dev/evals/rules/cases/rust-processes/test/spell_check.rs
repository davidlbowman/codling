use std::io::Result;
use std::process as os;

pub trait Checker {
    fn check(&self, text: &str) -> Result<Vec<String>>;
}

pub struct Program<F> {
    prepare: F,
}

impl Program<fn() -> os::Command> {
    pub fn aspell() -> Self {
        Self { prepare: || os::Command::new("aspell") } //?
    }
}

impl<F: Fn() -> os::Command> Checker for Program<F> {
    fn check(&self, text: &str) -> Result<Vec<String>> {
        let mut words: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            let answer = (self.prepare)().args(["-a", "--", word]).output()?; //~
            if answer.stdout.contains(&b'&') {
                words.push(word.to_owned());
            }
        }
        Ok(words)
    }
}

pub fn mark(text: &str, wrong: &[String]) -> String {
    text.split_whitespace()
        .map(|word| if wrong.iter().any(|other| other == word) { format!("*{word}*") } else { word.to_owned() })
        .collect::<Vec<_>>()
        .join(" ")
}
