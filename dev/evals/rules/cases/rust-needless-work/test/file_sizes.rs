use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::OnceLock;

static UNITS: OnceLock<Vec<String>> = OnceLock::new();

fn units() -> &'static [String] {
    UNITS.get_or_init(|| ["k", "M", "G"].iter().map(|prefix| format!("{prefix}B")).collect())
}

pub fn readable(bytes: u64) -> String {
    let mut left = bytes;
    let mut unit = None;
    for name in units() {
        if left < 1000 {
            break;
        }
        left /= 1000;
        unit = Some(name);
    }
    unit.map_or_else(|| format!("{bytes} bytes"), |unit| format!("{left} {unit}"))
}

pub fn sizes(paths: Vec<PathBuf>) -> io::Result<BTreeMap<PathBuf, u64>> {
    paths
        .into_iter()
        .map(|path| Ok((path.clone(), path.metadata()?.len())))
        .collect()
}

pub fn largest(sizes: &BTreeMap<PathBuf, u64>, count: usize) -> Vec<(u64, &PathBuf)> {
    let mut all: Vec<_> = sizes.iter().map(|(path, size)| (*size, path)).collect();
    all.sort_unstable_by(|left, right| right.cmp(left));
    all.truncate(count);
    all
}
