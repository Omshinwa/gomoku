//! GPS: Gomoku Position String
//! represents the game state as a string
//!
//! Format: `<size> <history>`, e.g. `9 40,41`.
//!
//! - `<size>` : goban size
//! - `<history>` moves played, comma separated, BLACK first
//!   A move = `y * size + x`.
//!   An empty history is written `-`.
//!
//! The engine itself shouldnt use GPS. This is to facilitate tests and debugging

use crate::{
    board::{Game, Snapshot},
    vec2::Vec2,
};

impl Game {
    /// Encode the position as a GPS string.
    pub fn to_gps(&self) -> String {
        let mut history = self
            .moves()
            .iter()
            .map(|m| (m.y * self.size() + m.x).to_string())
            .collect::<Vec<_>>()
            .join(",");

        if history.is_empty() {
            history = "-".to_string();
        }

        format!("{} {history}", self.size())
    }

    /// Decode a GPS string by replaying its history on an empty goban.
    /// Fails if a move is illegal.
    pub fn from_gps(gps: &str) -> Result<Self, String> {
        // quotes are ignored, so a GPS copied from the source code works too
        let gps = gps.replace('"', "");
        let mut fields = gps.split_whitespace();
        let size = fields.next().ok_or("no board size")?;
        let history = fields.next().unwrap_or("-");
        if let Some(extra) = fields.next() {
            return Err(format!("unexpected field {extra:?} in GPS"));
        }

        // do the size
        let size: usize = match size.parse() {
            Ok(n @ (9 | 13 | 15 | 19)) => n,
            _ => {
                return Err(format!(
                    "INVALID SIZE: expected 9, 13, 15 or 19, got {size:?}."
                ));
            }
        };
        let mut game = Game::new(size);

        // do the history
        if history == "-" {
            return Ok(game);
        }

        // the snapshot follows the replay, to check each move is legal
        let mut snap = Snapshot::new(size);
        for m in history.split(",") {
            let coord: usize = m
                .parse()
                .map_err(|_| format!("bad move {m:?} in history"))?;
            let mov = Vec2::new(coord % size, coord / size);
            if !snap.is_move_legal(mov, game.turn()) {
                return Err(format!("Illegal move: {m:?} tried to play at {mov:?}"));
            }
            snap.play(mov, game.turn());
            game.play(mov);
        }
        Ok(game)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Color;

    #[test]
    fn round_trip() {
        // on a 9x9, black's last move at (3, 0) captures the white pair at (1, 0) and (2, 0)
        let gps = "9 0,1,80,2,3";
        let game = Game::from_gps(gps).unwrap();
        assert_eq!(game.size(), 9);
        let mut snap = Snapshot::new(game.size());
        game.fill_snapshot(&mut snap);
        assert_eq!(snap[Vec2::new(0, 0)], Some(Color::Black));
        assert_eq!(snap[Vec2::new(1, 0)], None);
        assert_eq!(snap[Vec2::new(2, 0)], None);
        assert_eq!(snap[Vec2::new(3, 0)], Some(Color::Black));
        assert_eq!(snap[Vec2::new(8, 8)], Some(Color::Black));
        assert_eq!(snap.captured(Color::Black), 2);
        assert_eq!(snap.captured(Color::White), 0);
        assert_eq!(game.turn(), Color::White);
        assert_eq!(game.to_gps(), gps);
    }

    #[test]
    fn encodes_a_played_game() {
        let mut game = Game::new(9);
        game.play(Vec2::new(4, 4));
        assert_eq!(game.to_gps(), "9 40");
    }

    #[test]
    fn empty_history_is_a_dash() {
        let fresh = Game::new(19);
        assert_eq!(fresh.to_gps(), "19 -");
        // when decoding, the history can also be left out
        for gps in ["19 -", "19"] {
            let game = Game::from_gps(gps).unwrap();
            assert!(!game.can_undo());
            assert_eq!(game.to_gps(), "19 -");
        }
    }

    #[test]
    fn decodes_moves_row_by_row() {
        let game = Game::from_gps("9 40,41,49").unwrap();
        assert_eq!(
            game.moves(),
            [Vec2::new(4, 4), Vec2::new(5, 4), Vec2::new(4, 5)]
        );
        assert_eq!(game.turn(), Color::White);
    }

    #[test]
    fn ignores_quotes() {
        for gps in ["\"9 40,41\"", " \"9 40,41\" "] {
            assert_eq!(Game::from_gps(gps).unwrap().to_gps(), "9 40,41");
        }
    }

    #[test]
    fn rejects_bad_input() {
        for gps in [
            "",
            "8",
            "nine",
            "99999999999999999999",
            "9 40,abc",
            "9 40,", // trailing comma
            "9 - extra",
        ] {
            assert!(Game::from_gps(gps).is_err(), "{gps:?} should be rejected");
        }
    }

    #[test]
    fn rejects_illegal_moves() {
        // black to play, 40 would make a free three on both row 4 and column 4
        let double_three = "9 38,0,39,8,22,72,31,80";
        // black has five in a row on row 4, the game is over
        let five = "9 36,72,37,73,38,74,39,75,40";
        assert!(Game::from_gps(double_three).is_ok());
        assert!(Game::from_gps(five).is_ok());

        for gps in [
            "9 40,40", // occupied
            "9 81",    // off the board
            "9 38,0,39,8,22,72,31,80,40",
            "9 36,72,37,73,38,74,39,75,40,76",
        ] {
            assert!(Game::from_gps(gps).is_err(), "{gps:?} should be rejected");
        }
    }
}
