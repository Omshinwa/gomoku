// tests/captures.rs
use gomoku::board::{Color, Snapshot};

#[test]
fn capturing_a_pair_increments_the_score() {
    let mut game = Snapshot::new(19);
    // black, white, white, black on a row -> black captures
    for (i, (x, y)) in [(9, 9), (10, 9), (5, 5), (11, 9), (12, 9)]
        .into_iter()
        .enumerate()
    {
        game.play(
            y * 19 + x,
            if i % 2 == 0 {
                Color::Black
            } else {
                Color::White
            },
        );
    }
    assert_eq!(game.captured(Color::Black), 2);
}
