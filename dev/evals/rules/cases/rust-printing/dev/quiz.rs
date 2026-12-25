mod term {
    pub use std::io::*;
    pub use std::println as say; //?
}

pub mod quiz {
    use super::term::{self, BufRead, Write, say};

    pub struct Question {
        pub text: &'static str,
        pub answer: &'static str,
    }

    pub fn is_right(question: &Question, answer: &str) -> bool {
        answer.trim().eq_ignore_ascii_case(question.answer)
    }

    pub fn ask(question: &Question, input: &mut impl BufRead) -> term::Result<bool> {
        term::stdout() //~
            .write_all(question.text.as_bytes())
            .and_then(|()| term::stdout().flush())?; //?
        let mut answer = String::new();
        input.read_line(&mut answer)?;
        let right = is_right(question, &answer);
        say!("{}", if right { "Yes!" } else { "No." }); //~
        Ok(right)
    }

    pub fn grade(right: usize, all: usize) -> String {
        format!("{right} of {all}")
    }
}
