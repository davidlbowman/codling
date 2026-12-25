use std::ops::Index;

pub struct TileMap<const W: usize, const H: usize> {
    tiles: [[u8; W]; H],
}

trait Grid {
    fn at(&self, x: usize, y: usize) -> Option<&u8>;
}

impl<const W: usize, const H: usize> Grid for TileMap<W, H> {
    fn at(&self, x: usize, y: usize) -> Option<&u8> {
        // Both are checked here, so the unchecked calls stay inside the rows.
        (x < W && y < H).then(|| unsafe { self.tiles.get_unchecked(y).get_unchecked(x) })
    }
}

impl<const W: usize, const H: usize> Index<(usize, usize)> for TileMap<W, H> {
    type Output = u8;

    fn index(&self, (x, y): (usize, usize)) -> &u8 {
        self.at(x, y).expect("the caller asks for a tile on the map")
    }
}

impl<const W: usize, const H: usize> TileMap<W, H> {
    // Tiles are drawn from the top left, so the loop order matters for the cache.
    #[allow(clippy::needless_range_loop)] //?
    pub fn solid(&self) -> usize {
        let mut count = 0;
        for y in 0..H {
            for x in 0..W {
                count += usize::from(self.tiles[y][x] == 1);
            }
        }
        count
    }
}
