//! Check the legality of a move.
//!
//! A move is legal if:
//!     * less than 10 stones captured
//!     * if there's already 5 aligned, the move capture them
//!     * it doesnt create two 'free-threes' (unless if it's a capture)
//!     * it doesnt move into a capture: O X X O where one X is the new stone.
//!       No exception for a capture or for answering a five, unless the move's
//!       own captures break every such pattern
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

    /// Would `player` at `pos` be sandwiched once its own captures are off the board?
    fn is_moving_into_capture(&self, player: Color, pos: Vec2) -> bool {
        let them = Some(player.other());
        let connections = self.compute_move(pos, player).connections;
        let removed = self.get_captures_pos(player, pos);
        let end = |i: usize| {
            let (dx, dy) = DIRECTIONS[i];
            let k = connections[i] as isize + 1;
            self.offset(pos, (dx * k, dy * k))
                .filter(|p| !removed.contains(p))
                .and_then(|p| self[p])
        };
        (0..4).any(|i| {
            connections[i] + connections[i + 4] + 1 == STONES_PER_CAPTURE
                && end(i) == them
                && end(i + 4) == them
        })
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
        // moving into a capture is never legal, whatever comes next
        let candidates = self
            .iter()
            .filter(|&(_, sq)| sq.is_none())
            .map(|(pos, _)| pos)
            .filter(|&pos| !self.is_moving_into_capture(color, pos));
        if let Some(last) = self.last
            && last.is_winning()
        {
            // must be captures that save the game
            return candidates
                .filter(|&pos| self.breaks_fives(last, color, pos))
                .collect();
        }
        // else, only keep the moves that are non double three
        candidates
            .filter(|&pos| {
                !self.get_captures(color, pos).is_empty() || !self.is_double_three(color, pos)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {

    use crate::board::{Color, Game};
    use crate::vec2::Vec2;

    #[test]
    fn double_three_is_allowed_when_it_captures() {
        // black (7, 7) makes free threes on row 7 and column 7,
        // and captures the white pair (8, 8), (9, 9) against (10, 10)
        let game = Game::from_gps("15 110,128,111,144,82,0,97,14,160,210").unwrap();
        let snapshot = game.to_snapshot();
        let double_three = Vec2::new(7, 7);

        assert!(snapshot.is_double_three(Color::Black, double_three));
        assert!(snapshot.legal_moves(Color::Black).contains(&double_three));
    }

    #[test]
    fn five_only_allows_the_capture_that_breaks_it() {
        // black five on row 7, (3, 7) to (7, 7), the last move.
        // (7, 6) takes (7, 7), (7, 8) out of it,
        // (10, 2) takes a pair that is not part of it
        let game =
            Game::from_gps("15 127,142,41,43,42,0,108,14,109,210,110,224,111,7,112").unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(!move_list.contains(&Vec2::new(10, 2)));
        assert_eq!(move_list, vec![Vec2::new(7, 6)]);
    }

    #[test]
    fn five_allows_a_capture_that_reaches_ten() {
        // currently only when they can reach 10 are they allowed
        let game = Game::from_gps(
            "15 1,0,2,3,31,30,32,33,61,60,62,63,91,90,92,93,206,208,207,14,155,224,156,119,157,10,158,217,159",
        )
        .unwrap();
        let snapshot = game.to_snapshot();
        assert_eq!(snapshot.captured(Color::White), 8);

        let move_list = snapshot.legal_moves(game.turn());
        assert_eq!(move_list, vec![Vec2::new(10, 13)]);
    }

    #[test]
    fn two_fives_need_a_capture_that_breaks_both() {
        let game = Game::from_gps(
            "15 125,140,128,144,108,0,109,14,110,210,111,224,52,12,67,180,82,212,97,194,112",
        )
        .unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(!move_list.contains(&Vec2::new(5, 6)));
        assert_eq!(move_list, vec![Vec2::new(6, 6)]);
    }

    #[test]
    fn cannot_move_into_a_capture() {
        let game = Game::from_gps("15 109,110,112,0,224").unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(!move_list.contains(&Vec2::new(6, 7)));
        assert!(move_list.contains(&Vec2::new(10, 10)));
    }

    #[test]
    fn capturing_elsewhere_does_not_allow_moving_into_a_capture() {
        // white (6, 7) lands between black (4, 7) and (7, 7) next to white (5, 7);
        // its capture of (6, 8), (6, 9) leaves both of them on the board
        let game = Game::from_gps("15 109,110,112,156,126,0,141").unwrap();
        let snapshot = game.to_snapshot();
        let sandwiched = Vec2::new(6, 7);

        assert!(!snapshot.get_captures(Color::White, sandwiched).is_empty());
        assert!(!snapshot.legal_moves(Color::White).contains(&sandwiched));
    }

    #[test]
    fn can_move_into_a_capture_by_capturing_a_flanker() {
        // white (6, 7) lands between black (4, 7) and (7, 7) next to white (5, 7),
        // and captures (7, 7), (8, 7) against (9, 7)
        let game = Game::from_gps("15 109,110,112,114,113").unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(move_list.contains(&Vec2::new(6, 7)));
    }

    #[test]
    fn every_sandwich_has_to_be_broken() {
        // same capture, but column 6 still has black (6, 6) and (6, 9)
        // around white (6, 7), (6, 8)
        let game = Game::from_gps("15 109,110,112,114,113,126,96,0,141").unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(!move_list.contains(&Vec2::new(6, 7)));
    }

    #[test]
    fn cannot_answer_a_five_by_moving_into_a_capture() {
        // white (7, 6) would take (7, 7), (7, 8) out of the five on row 7,
        // but lands between black (6, 6) and (9, 6) next to white (8, 6)
        let game =
            Game::from_gps("15 127,142,96,98,99,0,108,14,109,210,110,224,111,7,112").unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(move_list.is_empty());
    }

    #[test]
    fn no_double_three() {
        let game = Game::from_gps("15 81,86,96,70,112,55,113,56").unwrap();

        let snapshot = game.to_snapshot();
        let move_list = snapshot.legal_moves(game.turn());
        let normal_move = Vec2::new(5, 7);
        let double_free = Vec2::new(6, 7);
        assert!(!move_list.contains(&double_free));
        assert!(move_list.contains(&normal_move));
        let move_list = snapshot.legal_moves(game.turn().other());
        let double_free = Vec2::new(9, 3);
        assert!(!move_list.contains(&double_free));
        assert!(move_list.contains(&normal_move));
    }
}
