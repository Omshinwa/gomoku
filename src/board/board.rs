use std::fmt;

pub use super::square::Square;

pub const BOARD_SIDE: usize = 19;
pub const SQUARE_COUNT: usize = BOARD_SIDE * BOARD_SIDE;

pub struct Board([Square; SQUARE_COUNT]);

impl Board {
    pub fn new() -> Self {
        Board([Square::Empty; SQUARE_COUNT])
    }
    pub fn get(&self, x: usize, y: usize) -> Square {
        self.0[y * BOARD_SIDE + x]
    }
}

use std::ops::{Index, IndexMut};

// board[42]
impl Index<usize> for Board {
    type Output = Square;
    fn index(&self, i: usize) -> &Self::Output {
        return &self.0[i];
    }
}
impl IndexMut<usize> for Board {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.0[i]
    }
}

// display

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for y in 0..BOARD_SIDE {
            for x in 0..BOARD_SIDE {
                if x != 0 {
                    write!(f, " ")?;
                }
                write!(f, "{}", self.get(x, y).to_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
