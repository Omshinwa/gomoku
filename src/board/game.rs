use crate::{
    board::{AnyGoban, Color, Square},
    vec2::Vec2,
};

mod legality;

struct HistoryMove {
    pos: Vec2,
    captures: Captures,
}

/// One played move, as exposed by [`Game::history`].
pub struct HistoryEntry {
    pub pos: Vec2,
    pub color: Color,
    /// Whether the move captured at least one pair.
    pub captured: bool,
}

const STONES_PER_CAPTURE: u8 = 2;
const STONES_TO_WIN: u8 = 10; // 5 pairs

pub const DIRECTIONS: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Bitmask of directions, as indices into [`DIRECTIONS`], in which a move captures
/// a pair. Stored in `HistoryMove`.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
struct Captures(u8);

impl Captures {
    fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn insert(&mut self, dir: usize) {
        self.0 |= 1 << dir;
    }

    fn iter(self) -> impl Iterator<Item = (isize, isize)> {
        DIRECTIONS
            .into_iter()
            .enumerate()
            .filter(move |(i, _)| self.0 >> i & 1 == 1)
            .map(|(_, d)| d)
    }
    // move | tells the closure to take its own copy of self instead of borrowing it.
}

pub struct Game {
    goban: AnyGoban,
    history: Vec<HistoryMove>,
    turn: Color,
    captured: [u8; 2],
}

impl Game {
    /// `pos` offset by a signed direction
    /// returns `None` if that lands off board
    fn offset(&self, pos: Vec2, d: (isize, isize)) -> Option<Vec2> {
        let next = pos.checked_add_signed(d)?;
        let n = self.goban.size();
        (next.x < n && next.y < n).then_some(next)
    }

    pub fn new(goban: AnyGoban) -> Self {
        Self {
            goban,
            history: Vec::new(),
            turn: Color::Black,
            captured: [0, 0],
        }
    }

    pub fn play(&mut self, pos: Vec2) {
        let captures: Captures = self.get_captures(self.turn, pos);
        // do the capture
        for d in captures.iter() {
            let mut pos_tmp = pos;
            for _ in 0..STONES_PER_CAPTURE {
                pos_tmp = self
                    .offset(pos_tmp, d)
                    .expect("capture direction was bounds-checked");
                self.goban[pos_tmp] = Square::Empty;
            }
            self.captured[self.turn as usize] += STONES_PER_CAPTURE;
        }
        self.goban[pos] = Square::Stone(self.turn);
        self.history.push(HistoryMove { pos, captures });
        self.turn = self.turn.other();
    }

    /// If `player` places a stone at `pos`, which directions capture a pair?
    /// Ignores whatever currently is at `pos`, caller ensures it's empty
    fn get_captures(&self, player: Color, pos: Vec2) -> Captures {
        debug_assert!(
            self.goban[pos] == Square::Empty,
            "get_captures on an occupied square"
        );

        let mut captures = Captures::default();
        'dir8: for (i, d) in DIRECTIONS.into_iter().enumerate() {
            let mut curr_pos = pos;
            // stones in the middle should be the opposite color
            for _ in 0..STONES_PER_CAPTURE {
                let Some(next) = self.offset(curr_pos, d) else {
                    continue 'dir8; // ran off the board: no capture this way
                };
                curr_pos = next;
                if self.goban[curr_pos] != Square::Stone(player.other()) {
                    continue 'dir8;
                }
            }
            // then the last stone should be the player's color
            let Some(next) = self.offset(curr_pos, d) else {
                continue 'dir8; // ran off the board: no capture this way
            };
            if self.goban[next] != Square::Stone(player) {
                continue 'dir8;
            }
            captures.insert(i);
        }
        captures
    }

    pub fn undo(&mut self) -> bool {
        let Some(last) = self.history.pop() else {
            return false;
        };
        self.turn = self.turn.other();
        self.goban[last.pos] = Square::Empty;

        let victim = Square::Stone(self.turn.other());
        for d in last.captures.iter() {
            let mut pos_tmp = last.pos;
            for _ in 0..STONES_PER_CAPTURE {
                pos_tmp = self
                    .offset(pos_tmp, d)
                    .expect("capture direction was bounds-checked");
                self.goban[pos_tmp] = victim;
            }
            self.captured[self.turn as usize] -= STONES_PER_CAPTURE;
        }
        true
    }

    pub fn size(&self) -> usize {
        self.goban.size()
    }

    /// The color whose turn it is to play.
    pub fn turn(&self) -> Color {
        self.turn
    }

    pub fn stone(&self, pos: Vec2) -> Square {
        self.goban[pos]
    }

    /// Every intersection with its content, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Vec2, Square)> + '_ {
        self.goban.iter()
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    /// How many enemy stones `color` has captured so far.
    pub fn captured(&self, color: Color) -> u8 {
        self.captured[color as usize]
    }

    /// The moves played so far, oldest first.
    pub fn history(&self) -> impl Iterator<Item = HistoryEntry> + '_ {
        self.history.iter().enumerate().map(|(i, m)| HistoryEntry {
            pos: m.pos,
            // `new` starts on Black and every play/undo flips the turn, so the
            // colors strictly alternate from the first move.
            color: if i % 2 == 0 {
                Color::Black
            } else {
                Color::White
            },
            captured: !m.captures.is_empty(),
        })
    }
}
