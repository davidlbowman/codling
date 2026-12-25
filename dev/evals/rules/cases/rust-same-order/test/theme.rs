use std::collections::HashMap;

macro_rules! dump {
    ($items:expr, $out:expr) => {
        for (name, value) in $items {
            $out.push(format!("--{name}: {value};"));
        }
    };
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub colors: HashMap<String, String>,
    pub sizes: Vec<(String, u8)>,
}

pub fn css(theme: &Theme) -> Vec<String> {
    let mut lines = Vec::new();
    dump!(&theme.sizes, lines);
    dump!(&theme.colors, lines); //~
    lines
}

pub fn key(theme: &Theme) -> String {
    format!("{theme:?}") //~
}

pub fn name_of<'a>(theme: &'a Theme, color: &str) -> Option<&'a str> {
    theme
        .colors
        .iter() //~
        .find(|(_, value)| *value == color)
        .map(|(name, _)| name.as_str())
}

pub fn has(theme: &Theme, color: &str) -> bool {
    theme.colors.values().any(|value| value == color)
}
