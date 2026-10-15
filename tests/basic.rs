// tests/captures.rs
use gomoku::board::{AnyGoban, Color, Game, Goban};
use gomoku::vec2::Vec2;

#[test]
fn capturing_a_pair_increments_the_score() {
    let mut game = Game::new(AnyGoban::Goban19(Box::new(Goban::empty())));
    // black, white, white, black on a row -> black captures
    for pos in [(9, 9), (10, 9), (5, 5), (11, 9), (12, 9)] {
        game.play(Vec2::new(pos.0, pos.1));
    }
    assert_eq!(game.captured(Color::Black), 2);
}
