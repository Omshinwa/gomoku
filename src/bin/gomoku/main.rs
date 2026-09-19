use gomoku::board::{Board, Square};
fn main() {
    let mut board = Board::new();
    println!("{}", board);
    board[4] = Square::Black;
    board[40] = Square::Black;
    board[140] = Square::White;
    println!("{}", board);
}
