#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// Colors are small, so `.clone()` would do the same as a copy here.
pub fn blend(a: Rgb, b: Rgb) -> Rgb {
    let half = |x: u8, y: u8| x / 2 + y / 2;
    Rgb(half(a.0, b.0), half(a.1, b.1), half(a.2, b.2))
}

pub fn clone_name(kind: &str) -> &'static str {
    match kind {
        "clone" => ".clone()",
        "own" => ".to_owned()",
        _ => ".to_string()",
    }
}

pub fn neighbours(palette: &[Rgb], index: usize) -> (Option<Rgb>, Option<Rgb>) {
    let before = index.checked_sub(1).and_then(|index| palette.get(index)).copied();
    let after = palette.get(index + 1).copied();
    (before, after)
}

pub fn gradient(palette: &[Rgb]) -> Vec<Rgb> {
    palette.windows(2).map(|pair| blend(pair[0], pair[1])).collect()
}
