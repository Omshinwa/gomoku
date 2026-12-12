use crate::{
    board::{Color, Snapshot},
    vec2::Vec2,
};

pub const STONES_PER_CAPTURE: u8 = 2;
pub const STONES_TO_WIN: u8 = 10; // 5 pairs

pub struct Game {
    moves: Vec<Vec2>,
    size: usize,
}

impl Game {
    pub fn new(size: usize) -> Self {
        Self {
            moves: Default::default(),
            size,
        }
    }
    pub fn turn(&self) -> Color {
        if self.moves.len().is_multiple_of(2) {
            Color::Black
        } else {
            Color::White
        }
    }

    pub fn undo(&mut self) -> bool {
        self.moves.pop().is_some()
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn can_undo(&self) -> bool {
        !self.moves.is_empty()
    }

    /// A new snapshot of the position, replaying every move.
    pub fn to_snapshot(&self) -> Snapshot {
        let mut snap = Snapshot::new(self.size);
        self.fill_snapshot(&mut snap);
        snap
    }

    /// Replays every move into `snap`, reusing its buffer instead of
    /// allocating a new one.
    pub fn fill_snapshot(&self, snap: &mut Snapshot) {
        snap.clear();
        for (i, m) in self.moves.iter().enumerate() {
            snap.play(
                *m,
                if i % 2 == 0 {
                    Color::Black
                } else {
                    Color::White
                },
            );
        }
    }

    pub fn moves(&self) -> &[Vec2] {
        &self.moves
    }

    pub fn play(&mut self, pos: Vec2) {
        self.moves.push(pos);
    }
}
