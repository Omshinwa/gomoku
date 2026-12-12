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

use crate::board::{
    Color, Pos,
    game::STONES_TO_WIN,
    snapshot::{Move, Snapshot},
};

impl Snapshot {
    /// If `player` places a stone at `pos`, which stones does it capture?
    /// Ignores whatever currently is at `pos`, caller ensures it's empty
    pub fn get_captures(&self, player: Color, pos: Pos) -> Vec<Pos> {
        debug_assert!(self[pos].is_none(), "get_captures on an occupied square");

        let them = Some(player.other());
        let mut captured = Vec::new();
        for d in self.directions() {
            let mut ray = self.ray(pos, d);
            // a pair of theirs, closed by one of ours
            if let (Some(a), Some(b), Some(end)) = (ray.next(), ray.next(), ray.next())
                && self[a] == them
                && self[b] == them
                && self[end] == Some(player)
            {
                captured.extend([a, b]);
            }
        }
        captured
    }

    /// Would `player` at `pos` form a free three on the line stepping `d`?
    fn is_free_three(&self, player: Color, pos: Pos, d: isize) -> bool {
        let (empty, own) = (Some(None), Some(Some(player)));

        // pos-4 ..= pos+4 along the line, `None` off the board
        let mut line = [None; 9];
        line[4] = own; // the stone we're testing
        for (k, p) in self.ray(pos, d).take(4).enumerate() {
            line[5 + k] = Some(self[p]);
        }
        for (k, p) in self.ray(pos, -d).take(4).enumerate() {
            line[3 - k] = Some(self[p]);
        }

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

    /// does this move make free threes on two or more lines?
    fn is_double_three(&self, player: Color, pos: Pos) -> bool {
        // the first four directions are the four lines through `pos`
        self.directions()[..4]
            .iter()
            .filter(|&&d| self.is_free_three(player, pos, d))
            .count()
            >= 2
    }

    /// does the move at `pos` answer the `fives`?
    /// true if there's no five; otherwise must be a capture that either
    /// breaks every five or reaches 10 captured stones
    fn breaks_fives(&self, last: Move, color: Color, pos: Pos) -> bool {
        // the opponent's last move made a five: only allow captures that break it
        let removed = self.get_captures(color, pos);
        if removed.is_empty() {
            return false;
        }
        // five-maker already lost 4 pairs: any capture that reaches 10 wins instead
        if self.captured(color) + removed.len() >= STONES_TO_WIN as usize {
            return true;
        }
        // recompute the alignment with the captured stones taken off the board
        !self.five_survives(last, &removed)
    }

    /// Generate all legal moves
    /// Empty if the game is over: ten stones captured, or a five that no
    /// capture can break
    /// Check for 5 in a row only with the last move in history
    pub fn legal_moves(&self, color: Color) -> Vec<Pos> {
        // a player who captured ten stones has won: nothing is left to play
        if self.captured(Color::Black) >= STONES_TO_WIN as usize
            || self.captured(Color::White) >= STONES_TO_WIN as usize
        {
            return Vec::new();
        }
        let empty = (0..self.goban.len()).filter(|&pos| self[pos].is_none());
        if let Some(last) = self.last
            && last.is_winning()
        {
            // must be captures that save the game
            return empty
                .filter(|&pos| self.breaks_fives(last, color, pos))
                .collect();
        }
        // else, only keep the moves that are non double three
        empty
            .filter(|&pos| {
                !self.get_captures(color, pos).is_empty() || !self.is_double_three(color, pos)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {

    use crate::board::{Color, Game, Pos};

    /// every game here is on a 15x15
    fn at(x: usize, y: usize) -> Pos {
        y * 15 + x
    }

    #[test]
    fn double_three_is_allowed_when_it_captures() {
        // black (7, 7) makes free threes on row 7 and column 7,
        // and captures the white pair (8, 8), (9, 9) against (10, 10)
        let game = Game::from_gps("15 110,128,111,144,82,0,97,14,160,210").unwrap();
        let snapshot = game.to_snapshot();
        let double_three = at(7, 7);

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

        assert!(!move_list.contains(&at(10, 2)));
        assert_eq!(move_list, vec![at(7, 6)]);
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
        assert_eq!(move_list, vec![at(10, 13)]);
    }

    #[test]
    fn two_fives_need_a_capture_that_breaks_both() {
        let game = Game::from_gps(
            "15 125,140,128,144,108,0,109,14,110,210,111,224,52,12,67,180,82,212,97,194,112",
        )
        .unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(!move_list.contains(&at(5, 6)));
        assert_eq!(move_list, vec![at(6, 6)]);
    }

    #[test]
    fn can_move_into_a_capture() {
        let game = Game::from_gps("15 109,110,112,0,224").unwrap();
        let move_list = game.to_snapshot().legal_moves(game.turn());

        assert!(move_list.contains(&at(6, 7)));
        assert!(move_list.contains(&at(10, 10)));
    }

    #[test]
    fn no_double_three() {
        let game = Game::from_gps("15 81,86,96,70,112,55,113,56").unwrap();

        let snapshot = game.to_snapshot();
        let move_list = snapshot.legal_moves(game.turn());
        let normal_move = at(5, 7);
        let double_free = at(6, 7);
        assert!(!move_list.contains(&double_free));
        assert!(move_list.contains(&normal_move));
        let move_list = snapshot.legal_moves(game.turn().other());
        let double_free = at(9, 3);
        assert!(!move_list.contains(&double_free));
        assert!(move_list.contains(&normal_move));
    }
}
