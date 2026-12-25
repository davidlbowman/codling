use std::fmt::{self, Formatter, Write};

pub enum Block {
    Heading(u8, String),
    Code(String),
    List(Vec<String>),
}

macro_rules! line {
    ($out:expr, $($text:tt)*) => { writeln!($out, $($text)*) };
}

impl Block {
    pub fn print(&self, out: &mut impl Write) -> fmt::Result {
        match self {
            Block::Heading(level, text) => {
                line!(out, "{} {text}", "#".repeat(usize::from(*level)))
            }
            Block::Code(code) => line!(out, "```\n{code}\n```"),
            Block::List(items) => items.iter().try_for_each(|item| line!(out, "- {item}")),
        }
    }
}

pub struct Page(pub Vec<Block>);

impl fmt::Display for Page {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|block| block.print(f))
    }
}

pub fn example() -> Page {
    Page(vec![
        Block::Heading(1, "Printing".to_owned()),
        Block::Code("println!(\"{}\", name);".to_owned()),
        Block::List(vec!["stdout".to_owned(), "stderr".to_owned()]),
    ])
}
