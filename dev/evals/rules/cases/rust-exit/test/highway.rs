use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Kilometer(pub u32);

pub struct Highway {
    exits: BTreeMap<Kilometer, String>,
}

pub fn exit(highway: &Highway, code: u32) -> Option<&str> {
    highway.exits.get(&Kilometer(code)).map(String::as_str)
}

impl Highway {
    pub fn new(exits: impl IntoIterator<Item = (u32, &'static str)>) -> Self {
        Self { exits: exits.into_iter().map(|(at, name)| (Kilometer(at), name.to_owned())).collect() }
    }

    pub fn next_exit(&self, from: Kilometer) -> Option<(Kilometer, &str)> {
        self.exits.range(from..).next().map(|(at, name)| (*at, name.as_str()))
    }
}

pub fn announce(highway: &Highway, at: Kilometer) -> String {
    match (exit(highway, at.0), highway.next_exit(at)) {
        (Some(name), _) => format!("Exit here for {name}"),
        (None, Some((Kilometer(next), name))) => format!("Exit {name} in {} km", next - at.0),
        (None, None) => "No more exits".to_owned(),
    }
}
