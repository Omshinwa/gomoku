//! Check the legality of a move.
//!
//! A move is legal if:
//!     * less than 10 stones captured
//!     * if there's already 5 aligned, the move capture them
//!     * it doesnt create two 'free-threes' (unless if it's a capture)
//!
//! A free-three is defined as a pattern one move away from _XXXX_.
//! All Free three move pattern:
//!     __XXX_   _XXX__   _X_XX_   _XX_X_
//! Example of NON free three move:
//!     O_XXX_O
//!
//! https://codeberg.org/42Gomoku/gomoku/issues/2
//!
//! currently, if there's 5 in a row, i test all 361 squares if it could
//! save the game, could be optimized? within 2 squares of a five stone

use crate::{
    board::{
        Color,
        game::{STONES_PER_CAPTURE, STONES_TO_WIN},
        snapshot::{Move, Snapshot},
    },
    vec2::Vec2,
};

/// The four lines through a point; each is walked both ways.
const AXES: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

pub const DIRECTIONS: [(isize, isize); 8] = [
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

/// Bitmask of directions, as indices into [`DIRECTIONS`], in which a move captures
/// a pair. Stored in `HistoryMove`.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Captures(u8);

impl Captures {
    fn is_empty(self) -> bool {
        self.0 == 0
    }

    fn insert(&mut self, dir: usize) {
        self.0 |= 1 << dir;
    }

    pub fn iter(self) -> impl Iterator<Item = (isize, isize)> {
        DIRECTIONS
            .into_iter()
            .enumerate()
            .filter(move |(i, _)| self.0 >> i & 1 == 1)
            .map(|(_, d)| d)
    }
}

impl Snapshot {
    /// If `player` places a stone at `pos`, which directions capture a pair?
    /// Ignores whatever currently is at `pos`, caller ensures it's empty
    pub fn get_captures(&self, player: Color, pos: Vec2) -> Captures {
        debug_assert!(self[pos].is_none(), "get_captures on an occupied square");

        let mut captures = Captures::default();
        'dir8: for (i, d) in DIRECTIONS.into_iter().enumerate() {
            let mut curr_pos = pos;
            // stones in the middle should be the opposite color
            for _ in 0..STONES_PER_CAPTURE {
                let Some(next) = self.offset(curr_pos, d) else {
                    continue 'dir8; // ran off the board: no capture this way
                };
                curr_pos = next;
                if self[curr_pos] != Some(player.other()) {
                    continue 'dir8;
                }
            }
            // then the last stone should be the player's color
            let Some(next) = self.offset(curr_pos, d) else {
                continue 'dir8; // ran off the board: no capture this way
            };
            if self[next] != Some(player) {
                continue 'dir8;
            }
            captures.insert(i);
        }
        captures
    }

    /// `pos` offset by a signed direction
    /// returns `None` if that lands off board
    pub fn offset(&self, pos: Vec2, d: (isize, isize)) -> Option<Vec2> {
        let next = pos.checked_add_signed(d)?;
        (next.x < self.size && next.y < self.size).then_some(next)
    }

    /// Would `player` at `pos` form a free three on the `axis` ?
    fn is_free_three(&self, player: Color, pos: Vec2, (dx, dy): (isize, isize)) -> bool {
        // pos-4 ..= pos+4 along the axis, `None` off the board
        let line: [Option<Option<Color>>; 9] = std::array::from_fn(|i| {
            let k = (i as isize) - 4;
            if k == 0 {
                return Some(Some(player)); // the stone we're testing
            }
            self.offset(pos, (dx * k, dy * k)).map(|p| self[p])
        });
        let (empty, own) = (Some(None), Some(Some(player)));

        // every 6-cell window whose inner four contains pos
        (0..4).any(|a| {
            let w = &line[a..a + 6];
            let inner = &w[1..5];
            w[0] == empty
                && w[5] == empty
                && inner.iter().filter(|&&s| s == own).count() == 3
                && inner.iter().filter(|&&s| s == empty).count() == 1
        })
    }

    /// does this move make free threes on two or more axes?
    fn is_double_three(&self, player: Color, pos: Vec2) -> bool {
        AXES.into_iter()
            .filter(|&axis| self.is_free_three(player, pos, axis))
            .count()
            >= 2
    }

    /// Convert .get_captures() to the position of the captures
    fn get_captures_pos(&self, player: Color, pos: Vec2) -> Vec<Vec2> {
        self.get_captures(player, pos)
            .iter()
            .flat_map(|d| {
                let first = self
                    .offset(pos, d)
                    .expect("capture direction was bounds-checked");
                let second = self
                    .offset(first, d)
                    .expect("capture direction was bounds-checked");
                [first, second]
            })
            .collect()
    }

    /// does the move at `pos` answer the `fives`?
    /// true if there's no five; otherwise must be a capture that either
    /// breaks every five or reaches 10 captured stones
    fn breaks_fives(&self, last: Move, color: Color, pos: Vec2) -> bool {
        // the opponent's last move made a five: only allow captures that break it
        let removed = self.get_captures_pos(color, pos);
        if removed.is_empty() {
            return false;
        }
        // five-maker already lost 4 pairs: any capture that reaches 10 wins instead
        if self.captured(color) + removed.len() >= STONES_TO_WIN as usize {
            return true;
        }
        // recompute the alignment with the captured stones taken off the board
        !self.five_survives(last, color.other(), &removed)
    }

    /// Generate all legal moves
    /// Empty if the game is over: ten stones captured, or a five that no
    /// capture can break
    /// Check for 5 in a row only with the last move in history
    pub fn legal_moves(&self, color: Color) -> Vec<Vec2> {
        // a player who captured ten stones has won: nothing is left to play
        if self.captured(Color::Black) >= STONES_TO_WIN as usize
            || self.captured(Color::White) >= STONES_TO_WIN as usize
        {
            return Vec::new();
        }
        if let Some(last) = self.last
            && last.is_winning()
        {
            // must be captures that save the game
            return self
                .iter()
                .filter(|&(_, sq)| sq.is_none())
                .map(|(pos, _)| pos)
                .filter(|&pos| self.breaks_fives(last, color, pos))
                .collect();
        }
        // else, only keep the moves that are non double three
        self.iter()
            .filter(|&(_, sq)| sq.is_none())
            .map(|(pos, _)| pos)
            .filter(|&pos| {
                !self.get_captures(color, pos).is_empty() || !self.is_double_three(color, pos)
            })
            .collect()
    }
}
