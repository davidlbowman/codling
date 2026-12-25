use std::collections::{BTreeSet, VecDeque};

pub struct Tile {
    pub x: u32,
    pub y: u32,
    pub pixels: Vec<u8>,
}

pub fn blank(tiles: &[Tile]) -> bool {
    let bytes: VecDeque<u8> = tiles.iter().flat_map(|tile| tile.pixels.iter().copied()).collect(); //~
    bytes.iter().all(|byte| *byte == 0)
}

pub fn brightness(tiles: &[Tile]) -> u64 {
    tiles
        .iter()
        .map(|tile| tile.pixels.iter().map(|pixel| u64::from(*pixel)).collect::<Vec<u64>>()) //~
        .map(|pixels| pixels.iter().sum::<u64>())
        .sum()
}

pub fn columns(tiles: &[Tile]) -> usize {
    let columns: BTreeSet<u32> = tiles.iter().map(|tile| tile.x).collect();
    columns.len()
}

pub fn shifted(tiles: &mut [Tile]) {
    let rows: Vec<u32> = tiles.iter().map(|tile| tile.y).collect();
    let last = rows.len().saturating_sub(1);
    for (index, tile) in tiles.iter_mut().enumerate() {
        tile.y = rows[last - index];
    }
}
