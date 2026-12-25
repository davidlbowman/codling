pub struct Robots<'a> {
    rules: Vec<(bool, &'a str)>,
}

macro_rules! rules {
    ($(#[$verb:ident($path:literal)])*) => {
        vec![$((stringify!($verb) == "allow", $path)),*]
    };
}

impl<'a> Robots<'a> {
    pub fn parse(text: &'a str) -> Self {
        let rules = text
            .lines()
            .filter_map(|line| line.split_once(':'))
            .filter_map(|(verb, path)| match verb.trim() {
                "Allow" => Some((true, path.trim())),
                "Disallow" => Some((false, path.trim())),
                _ => None,
            })
            .collect();
        Self { rules }
    }

    pub fn permits(&self, path: &str) -> bool {
        let longest = self.rules.iter().filter(|(_, p)| path.starts_with(p)).max_by_key(|(_, p)| p.len());
        longest.is_none_or(|(allow, _)| *allow)
    }
}

pub fn defaults() -> Robots<'static> {
    let rules = rules! {
        #[allow("/")]
        #[disallow("/admin")]
    };
    Robots { rules }
}
