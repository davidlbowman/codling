use std::env::var_os as setting;
use std::fmt::Display;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Colors {
    Never,
    Basic,
    Full,
}

impl Colors {
    pub fn detect(is_terminal: bool) -> Self {
        if !is_terminal || setting("NO_COLOR").is_some_and(|value| !value.is_empty()) { //~
            return Colors::Never;
        }
        match setting("COLORTERM") { //~
            Some(kind) if kind == "truecolor" => Colors::Full,
            _ => Colors::Basic,
        }
    }

    pub fn paint(self, text: impl Display, code: u8) -> String {
        match self {
            Colors::Never => text.to_string(),
            Colors::Basic => format!("\x1b[{}m{text}\x1b[0m", 30 + code % 8),
            Colors::Full => format!("\x1b[38;5;{code}m{text}\x1b[0m"),
        }
    }
}
