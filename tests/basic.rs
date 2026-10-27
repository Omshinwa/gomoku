// tests/captures.rs
use gomoku::board::{Color, Snapshot};
use gomoku::vec2::Vec2;

#[test]
fn capturing_a_pair_increments_the_score() {
    let mut game = Snapshot::new(19);
    // black, white, white, black on a row -> black captures
    for (i, pos) in [(9, 9), (10, 9), (5, 5), (11, 9), (12, 9)]
        .iter()
        .enumerate()
    {
        game.play(
            Vec2::new(pos.0, pos.1),
            if i % 2 == 0 {
                Color::Black
            } else {
                Color::White
            },
        );
    }
    assert_eq!(game.captured(Color::Black), 2);
}
