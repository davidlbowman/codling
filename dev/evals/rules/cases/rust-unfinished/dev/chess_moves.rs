#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square {
    pub file: i8,
    pub rank: i8,
}

#[derive(Debug, Clone, Copy)]
pub enum Piece {
    Knight,
    King,
    Pawn,
}

impl Square {
    fn offset(self, (file, rank): (i8, i8)) -> Option<Self> {
        let next = Self { file: self.file + file, rank: self.rank + rank };
        ((0..8).contains(&next.file) && (0..8).contains(&next.rank)).then_some(next)
    }
}

const KNIGHT: [(i8, i8); 8] =
    [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const KING: [(i8, i8); 8] =
    [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];

pub fn moves(piece: Piece, from: Square) -> Vec<Square> {
    let steps: &[(i8, i8)] = match piece {
        Piece::Knight => &KNIGHT,
        Piece::King => &KING,
        // TODO: en passant and the double step //?
        Piece::Pawn => &[(0, 1)],
    };
    steps.iter().filter_map(|step| from.offset(*step)).collect()
}

pub fn is_check(_king: Square, _attackers: &[(Piece, Square)]) -> bool {
    // FIXME: always says no until the attack tables are there //~
    false //?
}
