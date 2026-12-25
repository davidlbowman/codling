use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Point(pub f64, pub f64);

fn distance(from: Point, to: Point) -> f64 {
    (from.0 - to.0).hypot(from.1 - to.1)
}

fn path_length(points: &[Point]) -> f64 {
    points.windows(2).map(|pair| distance(pair[0], pair[1])).sum()
}

pub fn cost(points: &[Point], known: Option<f64>) -> f64 {
    known.map_or(path_length(points), |known| known * 1.1) //~
}

pub fn cheaper(points: &[Point], known: Option<f64>) -> Option<f64> {
    known.or(Some(path_length(points))) //~
}

pub fn cached<'a>(cache: &'a mut HashMap<u32, f64>, id: u32, points: &[Point]) -> &'a f64 {
    cache.entry(id).or_insert_with(|| path_length(points))
}

pub fn detour(points: &[Point], limit: Option<f64>) -> bool {
    let length = path_length(points); //?
    limit.is_some_and(|limit| length > limit)
}
