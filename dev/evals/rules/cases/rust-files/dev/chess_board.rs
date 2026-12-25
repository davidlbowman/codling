/// A column of the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct File(u8);

impl File {
    pub fn open(board: &Board, letter: char) -> Option<Self> {
        let file = File((letter as u8).checked_sub(b'a').filter(|index| *index < 8)?);
        file.is_open(board).then_some(file)
    }

    pub fn is_open(self, board: &Board) -> bool {
        board.pawns.iter().all(|(file, _)| *file != self)
    }

    pub fn letter(self) -> char {
        (b'a' + self.0) as char
    }
}

pub struct Board {
    pawns: Vec<(File, u8)>,
}

impl Board {
    pub fn read(text: &str) -> Self {
        let pawns = text
            .split_whitespace()
            .filter_map(|square| match square.as_bytes() {
                [file @ b'a'..=b'h', rank @ b'1'..=b'8'] => Some((File(file - b'a'), rank - b'0')),
                _ => None,
            })
            .collect();
        Self { pawns }
    }

    pub fn write(&self) -> String {
        let squares: Vec<String> =
            self.pawns.iter().map(|(file, rank)| format!("{}{rank}", file.letter())).collect();
        squares.join(" ")
    }
}
