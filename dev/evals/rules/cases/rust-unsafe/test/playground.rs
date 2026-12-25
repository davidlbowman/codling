use std::fmt::Write;

pub struct Snippet {
    pub title: &'static str,
    pub code: &'static str,
}

pub const SNIPPETS: [Snippet; 2] = [
    Snippet { title: "Raw pointers", code: "let x = 5;\nlet p = &raw const x;\nunsafe { *p }" },
    Snippet {
        title: "Transmute",
        code: r#"
            let bits: u32 = unsafe {
                std::mem::transmute(1.0f32)
            };
        "#,
    },
];

macro_rules! keyword {
    (unsafe) => { "unsafe" };
    ($other:ident) => { stringify!($other) };
}

pub fn highlight(code: &str) -> String {
    let mut out = String::new();
    for word in code.split_inclusive(char::is_whitespace) {
        let known = [keyword!(unsafe), keyword!(async), "let"].contains(&word.trim());
        let written = if known { write!(out, "<b>{word}</b>") } else { write!(out, "{word}") };
        written.expect("writing to a string cannot fail");
    }
    out
}

/* The examples were in one function before:
   unsafe { run_all() }
*/
pub fn r#unsafe() -> usize {
    SNIPPETS.iter().filter(|snippet| snippet.code.contains("unsafe")).count()
}
