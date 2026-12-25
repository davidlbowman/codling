use std::fmt::Display;

pub(crate) enum Rule {
    Quiet { from: u8, until: u8 },
    NoPets,
}

pub(crate) trait Explain {
    fn explain(&self) -> String;

    fn shout(&self) -> String {
        self.explain().to_uppercase()
    }
}

impl Explain for Rule {
    fn explain(&self) -> String {
        match self {
            Rule::Quiet { from, until } => format!("no noise from {from} until {until}"),
            Rule::NoPets => r#"pub fn pets() -> ! { panic!("no") }"#.to_owned(),
        }
    }
}

macro_rules! rules {
    ($($rule:expr),*) => { vec![$($rule),*] };
}

pub(crate) fn standard() -> Vec<Rule> {
    rules![Rule::Quiet { from: 22, until: 7 }, Rule::NoPets]
}

pub(crate) fn print(items: &[impl Display]) {
    for r#pub in items {
        println!("{}", r#pub);
    }
}
