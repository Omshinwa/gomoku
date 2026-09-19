#[derive(Clone, Copy)]
pub enum Square {
    Empty,
    White,
    Black,
}

impl Square {
    pub fn to_char(self) -> char {
        match self {
            Square::Empty => '.',
            Square::White => 'O',
            Square::Black => 'X',
        }
    }
}
