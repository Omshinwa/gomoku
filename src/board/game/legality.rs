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

use super::{Game, STONES_TO_WIN};

use crate::{
    board::{Color, Square},
    vec2::Vec2,
};

/// The four lines through a point; each is walked both ways.
const AXES: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

impl Game {
    /// Would `player` at `pos` form a free three on the `axis` ?
    fn is_free_three(&self, player: Color, pos: Vec2, (dx, dy): (isize, isize)) -> bool {
        // pos-4 ..= pos+4 along the axis, `None` off the board
        let line: [Option<Square>; 9] = std::array::from_fn(|i| {
            let k = (i as isize) - 4;
            if k == 0 {
                return Some(Square::Stone(player)); // the stone we're testing
            }
            self.offset(pos, (dx * k, dy * k)).map(|p| self.goban[p])
        });
        let (empty, own) = (Some(Square::Empty), Some(Square::Stone(player)));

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

    /// from the last move, find and collect all stones that make 5+ lines
    fn collect_last_fives(&self) -> Vec<Vec<Vec2>> {
        let Some(last) = self.history.last() else {
            return Vec::new();
        };
        // a move never captures its own stone, so this square is never empty
        let stone = self.goban[last.pos];
        let mut res = Vec::new();
        for (dx, dy) in AXES {
            // back up to the first stone of the run
            let mut start = last.pos;
            while let Some(prev) = self.offset(start, (-dx, -dy))
                && self.goban[prev] == stone
            {
                start = prev;
            }
            // then collect forward, in order
            let mut run = vec![start];
            let mut cur = start;
            while let Some(next) = self.offset(cur, (dx, dy))
                && self.goban[next] == stone
            {
                run.push(next);
                cur = next;
            }
            if run.len() >= 5 {
                res.push(run);
            }
        }
        res
    }

    /// does the move at `pos` answer the `fives`?
    /// true if there's no five; otherwise must be a capture that either
    /// breaks every five or reaches 10 captured stones
    fn breaks_fives(&self, pos: Vec2, fives: &[Vec<Vec2>]) -> bool {
        if fives.is_empty() {
            return true;
        }
        /// Does removing `removed` leave every stretch of `run` shorter than 5?
        fn breaks_five(run: &[Vec2], removed: &[Vec2]) -> bool {
            let (mut best, mut cur) = (0, 0);
            for p in run {
                if removed.contains(p) {
                    cur = 0;
                } else {
                    cur += 1;
                    best = best.max(cur);
                }
            }
            best < 5
        }

        // the opponent's last move made a five: only allow captures that break it
        let removed = self.get_captures_pos(self.turn, pos);
        // five-maker already lost 4 pairs: any capture that reaches 10 wins instead
        let wins_by_capture =
            self.captured(self.turn) as usize + removed.len() >= STONES_TO_WIN as usize;
        !removed.is_empty()
            && (wins_by_capture || fives.iter().all(|run| breaks_five(run, &removed)))
    }

    /// Generate all legal moves
    /// Empty if game over
    /// Check for 5 in a row only with the last move in history
    pub fn legal_moves(&self) -> Vec<Vec2> {
        if self.captured(Color::Black) >= STONES_TO_WIN
            || self.captured(Color::White) >= STONES_TO_WIN
        {
            return Vec::new();
        }
        let fives = self.collect_last_fives(); // compute once

        if !fives.is_empty() {
            // must be captures that save the game
            return self
                .iter()
                .filter(|&(_, sq)| sq == Square::Empty)
                .map(|(pos, _)| pos)
                .filter(|&pos| self.breaks_fives(pos, &fives))
                .collect();
        }
        // else, only keep the moves that are non double three
        self.iter()
            .filter(|&(_, sq)| sq == Square::Empty)
            .map(|(pos, _)| pos)
            .filter(|&pos| {
                !self.get_captures(self.turn, pos).is_empty()
                    || !self.is_double_three(self.turn, pos)
            })
            .collect()
    }
}
