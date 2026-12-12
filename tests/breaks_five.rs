//! Endgame capture: a five only stands if the opponent cannot break it by
//! capturing a pair.

use gomoku::board::{Color, Pos, Snapshot};

/// The square at column `x`, row `y` of a `size` x `size` goban.
fn at(size: usize, x: usize, y: usize) -> Pos {
    y * size + x
}

fn board(size: usize, moves: &[((usize, usize), Color)]) -> Snapshot {
    let mut snap = Snapshot::new(size);
    for &((x, y), color) in moves {
        snap.play(at(size, x, y), color);
    }
    snap
}

/// Black has five on row 10 and a stone at (9, 11) above the five's last stone.
/// White at (9, 9) can take the pair (9, 11), (9, 10) — the pair is vertical,
/// and one of its stones is part of the horizontal five, so the five breaks.
#[test]
fn a_capture_can_take_a_stone_out_of_a_five() {
    let mut snap = board(
        19,
        &[
            ((9, 11), Color::Black),
            ((9, 9), Color::White),
            ((5, 10), Color::Black),
            ((0, 0), Color::White),
            ((6, 10), Color::Black),
            ((0, 2), Color::White),
            ((7, 10), Color::Black),
            ((0, 4), Color::White),
            ((8, 10), Color::Black),
            ((0, 6), Color::White),
            ((9, 10), Color::Black), // makes the five, and is the last move
        ],
    );

    let legal = snap.legal_moves(Color::White);
    assert_eq!(
        legal,
        vec![at(19, 9, 12)],
        "only the capture that breaks the five is left"
    );

    snap.play(at(19, 9, 12), Color::White);

    assert_eq!(snap.captured(Color::White), 2);
    assert_eq!(snap[at(19, 9, 10)], None);
    assert_eq!(snap[at(19, 9, 11)], None);
    assert_eq!(snap[at(19, 8, 10)], Some(Color::Black));
    assert!(
        !snap.legal_moves(Color::Black).is_empty(),
        "with the five broken, play carries on"
    );
}

/// Same five, but White's only capture is a diagonal pair that is not part of
/// it. The five survives, so nothing saves the game.
#[test]
fn a_capture_that_leaves_the_five_intact_does_not_save_it() {
    let snap = board(
        19,
        &[
            ((6, 6), Color::Black),
            ((8, 8), Color::White),
            ((7, 7), Color::Black),
            ((0, 0), Color::White),
            ((0, 5), Color::Black),
            ((8, 0), Color::White),
            ((1, 5), Color::Black),
            ((0, 8), Color::White),
            ((2, 5), Color::Black),
            ((0, 2), Color::White),
            ((3, 5), Color::Black),
            ((8, 2), Color::White),
            ((4, 5), Color::Black), // makes the five, and is the last move
        ],
    );

    let legal = snap.legal_moves(Color::White);

    assert!(
        !legal.contains(&at(19, 5, 5)),
        "capturing (6, 6) and (7, 7) does not touch the five"
    );
    assert!(legal.is_empty(), "no move saves the game, got {legal:?}");
}

/// A six in a row loses its end stone to a capture — but five stones remain, so
/// that capture does not break the line either.
#[test]
fn taking_one_stone_off_a_six_still_leaves_a_five() {
    let snap = board(
        19,
        &[
            ((5, 6), Color::Black),
            ((5, 4), Color::White),
            ((0, 5), Color::Black),
            ((0, 0), Color::White),
            ((1, 5), Color::Black),
            ((0, 2), Color::White),
            ((2, 5), Color::Black),
            ((0, 4), Color::White),
            ((3, 5), Color::Black),
            ((0, 6), Color::White),
            ((4, 5), Color::Black),
            ((0, 8), Color::White),
            ((5, 5), Color::Black), // the sixth stone, and the last move
        ],
    );

    let legal = snap.legal_moves(Color::White);

    assert!(
        !legal.contains(&at(19, 5, 7)),
        "removing (5, 6) and (5, 5) leaves five stones on the row"
    );
    assert!(legal.is_empty(), "no move saves the game, got {legal:?}");
}

#[test]
fn clear_forgets_the_last_move() {
    let mut snap = board(
        9,
        &[
            ((0, 5), Color::Black),
            ((1, 5), Color::Black),
            ((2, 5), Color::Black),
            ((3, 5), Color::Black),
            ((4, 5), Color::Black),
        ],
    );

    snap.clear();

    // a stale `last` would keep restricting the moves to captures
    assert_eq!(snap.legal_moves(Color::Black).len(), 9 * 9);
}

#[test]
fn a_capture_stays_legal_when_no_five_is_on_the_board() {
    let snap = board(
        9,
        &[
            ((1, 0), Color::Black),
            ((3, 0), Color::White),
            ((2, 0), Color::Black),
        ],
    );

    let legal = snap.legal_moves(Color::White);

    assert!(
        legal.contains(&at(9, 0, 0)),
        "capturing moves stay legal when no five is on the board"
    );
}

/// One capture: black at (3, row), a white pair at (1, row) and (2, row), and
/// black plays (0, row) to take the pair.
const fn capture_block(row: usize) -> [((usize, usize), Color); 5] {
    [
        ((3, row), Color::Black),
        ((1, row), Color::White),
        ((8, row), Color::Black),
        ((2, row), Color::White),
        ((0, row), Color::Black), // the capture
    ]
}

#[test]
fn ten_captured_stones_end_the_game() {
    let mut moves = Vec::new();
    for row in [0, 2, 4, 6, 8] {
        moves.extend(capture_block(row));
    }
    let snap = board(9, &moves);

    assert_eq!(snap.captured(Color::Black), 10);
    assert!(
        snap.legal_moves(Color::White).is_empty(),
        "black has already won on captures"
    );
    assert!(snap.legal_moves(Color::Black).is_empty());
}

#[test]
fn the_capture_that_reaches_ten_is_still_legal() {
    let mut moves = Vec::new();
    for row in [0, 2, 4, 6] {
        moves.extend(capture_block(row));
    }
    // set the fifth pair up, without taking it yet
    moves.extend([
        ((1, 8), Color::White),
        ((3, 8), Color::Black),
        ((2, 8), Color::White),
        ((8, 8), Color::Black),
        ((6, 6), Color::White), // black's turn again
    ]);
    let mut snap = board(9, &moves);
    assert_eq!(snap.captured(Color::Black), 8);

    let legal = snap.legal_moves(Color::Black);
    assert!(
        legal.contains(&at(9, 0, 8)),
        "the tenth capture must still be offered, got {legal:?}"
    );

    snap.play(at(9, 0, 8), Color::Black);
    assert_eq!(snap.captured(Color::Black), 10);
    assert!(snap.legal_moves(Color::White).is_empty());
}
