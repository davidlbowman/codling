use std::collections::BTreeMap;
use std::result::Result as Res;

type Layer = BTreeMap<String, String>;
type Text = String;

pub fn layer(source: &str) -> Res<Layer, Text> { //~
    source
        .lines()
        .map(|line| {
            let (key, value) = line.split_once(':').ok_or_else(|| line.to_owned())?; //?
            Ok((key.to_owned(), value.trim().to_owned()))
        })
        .collect()
}

pub fn merge(layers: impl IntoIterator<Item = Layer>) -> Layer {
    layers.into_iter().flatten().collect()
}

pub fn port(layer: &Layer) -> Option<Res<u16, std::num::ParseIntError>> {
    layer.get("port").map(|port| port.parse())
}

pub fn load(sources: &[&str]) -> Layer {
    let (good, bad): (Vec<_>, Vec<_>) = sources
        .iter()
        .map(|source| layer(source))
        .partition(|outcome| outcome.is_ok());
    for line in bad.into_iter().filter_map(Res::err) {
        eprintln!("skipping a file because of {line:?}");
    }
    merge(good.into_iter().flatten())
}
