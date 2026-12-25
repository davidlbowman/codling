mod os {
    pub use std::process::*;
}

pub mod repl {
    use super::os;
    use std::collections::HashMap;

    type Command = fn(&[&str]) -> String;

    pub struct Repl {
        commands: HashMap<&'static str, Command>,
    }

    fn quit(arguments: &[&str]) -> String {
        let code = arguments.first().and_then(|code| code.parse().ok());
        os::exit(code.unwrap_or_default()) //~
    }

    fn echo(arguments: &[&str]) -> String {
        arguments.join(" ")
    }

    impl Repl {
        pub fn new() -> Self {
            let crash: Command = |_| os::abort(); //~
            Self { commands: HashMap::from([("quit", quit as Command), ("echo", echo), ("crash", crash)]) }
        }

        pub fn run(&self, line: &str) -> Option<String> {
            let mut words = line.split_whitespace();
            let command = self.commands.get(words.next()?)?;
            let arguments: Vec<&str> = words.collect();
            Some(command(&arguments))
        }
    }
}
