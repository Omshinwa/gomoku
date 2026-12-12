mod legality;

use std::ops;

use crate::board::{Color, Pos};

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pos: Pos,
    connections: [u8; 8],
}

impl Move {
    pub fn is_winning(&self) -> bool {
        (0..4).any(|i| self.connections[i] + self.connections[i + 4] + 1 >= 5)
    }
}

pub struct Snapshot {
    goban: Vec<Option<Color>>,
    captures: (usize, usize),
    last: Option<Move>,
    size: usize,
}

impl Snapshot {
    pub fn new(size: usize) -> Self {
        Self {
            goban: vec![None; size * size],
            captures: (0, 0),
            size,
            last: None,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Pos, Option<Color>)> + '_ {
        self.goban.iter().copied().enumerate()
    }

    pub fn captured(&self, color: Color) -> usize {
        match color {
            Color::Black => self.captures.0,
            Color::White => self.captures.1,
        }
    }

    pub fn captured_mut(&mut self, color: Color) -> &mut usize {
        match color {
            Color::Black => &mut self.captures.0,
            Color::White => &mut self.captures.1,
        }
    }

    pub fn clear(&mut self) {
        self.captures = (0, 0);
        self.goban.fill(None);
        self.last = None;
    }

    /// The eight steps to a neighbour, clockwise from up.
    /// `[i + 4]` is the opposite of `[i]`, so the first four are the four
    /// lines through a square.
    fn directions(&self) -> [isize; 8] {
        let n = self.size as isize;
        [-n, 1 - n, 1, n + 1, n, n - 1, -1, -n - 1]
    }

    /// `pos` moved one step `d`, `None` if that lands off board
    fn offset(&self, pos: Pos, d: isize) -> Option<Pos> {
        let next = pos.checked_add_signed(d)?;
        // a step off the left or right edge wraps to the other side of the
        // board: the column jumps by `size - 1` instead of at most 1
        let wrapped = (next % self.size).abs_diff(pos % self.size) > 1;
        (next < self.goban.len() && !wrapped).then_some(next)
    }

    /// The squares from `pos` (excluded) stepping `d`, up to the edge.
    fn ray(&self, pos: Pos, d: isize) -> impl Iterator<Item = Pos> + '_ {
        std::iter::successors(self.offset(pos, d), move |&p| self.offset(p, d))
    }

    /// Would the alignment through `last.pos` still be five if `removed` were
    /// taken off the board?
    ///
    /// Walks the run [`Move::connections`] recorded on each axis, counting the
    /// longest stretch that `removed` leaves unbroken. A capture that takes the
    /// five maker itself needs no special case: it is just a gap in the walk.
    pub fn five_survives(&self, last: Move, removed: &[Pos]) -> bool {
        let dirs = self.directions();
        (0..4).any(|i| {
            // the run is last.pos + k * dirs[i], for k in -back..=fwd
            let back = last.connections[i + 4] as isize;
            let fwd = last.connections[i] as isize;
            let (mut best, mut cur) = (0, 0);
            for k in -back..=fwd {
                let p = last
                    .pos
                    .checked_add_signed(dirs[i] * k)
                    .expect("the run was walked on the board");
                if removed.contains(&p) {
                    cur = 0;
                } else {
                    cur += 1;
                    best = best.max(cur);
                }
            }
            best >= 5
        })
    }
}

impl ops::Index<Pos> for Snapshot {
    type Output = Option<Color>;
    fn index(&self, pos: Pos) -> &Self::Output {
        &self.goban[pos]
    }
}

impl ops::IndexMut<Pos> for Snapshot {
    fn index_mut(&mut self, pos: Pos) -> &mut Self::Output {
        &mut self.goban[pos]
    }
}

impl Snapshot {
    pub fn is_move_legal(&self, pos: Pos, color: Color) -> bool {
        // FIXME: improve
        self.legal_moves(color).contains(&pos)
    }

    fn compute_move(&self, pos: Pos, color: Color) -> Move {
        Move {
            pos,
            connections: self.directions().map(|d| {
                self.ray(pos, d)
                    .take_while(|&p| self[p] == Some(color))
                    .count() as u8
            }),
        }
    }

    pub fn play(&mut self, pos: Pos, color: Color) {
        self.last = Some(self.compute_move(pos, color));
        let captured = self.get_captures(color, pos);
        for &p in &captured {
            self[p] = None;
        }
        *self.captured_mut(color) += captured.len();
        self[pos] = Some(color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: usize = 9;

    fn at(x: usize, y: usize) -> Pos {
        y * SIZE + x
    }

    fn snapshot(moves: &[((usize, usize), Color)]) -> Snapshot {
        let mut snap = Snapshot::new(SIZE);
        for &((x, y), color) in moves {
            snap.play(at(x, y), color);
        }
        snap
    }

    fn five() -> Snapshot {
        snapshot(&[
            ((0, 4), Color::Black),
            ((1, 4), Color::Black),
            ((2, 4), Color::Black),
            ((3, 4), Color::Black),
            ((4, 4), Color::Black),
        ])
    }

    #[test]
    fn a_five_survives_a_capture_elsewhere() {
        let snap = five();
        let last = snap.last.unwrap();

        assert!(snap.five_survives(last, &[at(8, 8)]));
    }

    #[test]
    fn taking_the_five_maker_itself_breaks_the_five() {
        // black stone above the five maker, white behind it
        let snap = snapshot(&[
            ((4, 5), Color::Black),
            ((4, 3), Color::White),
            ((0, 4), Color::Black),
            ((1, 4), Color::Black),
            ((2, 4), Color::Black),
            ((3, 4), Color::Black),
            ((4, 4), Color::Black),
        ]);
        let last = snap.last.unwrap();
        let captured = [at(4, 5), at(4, 4)];

        assert!(!snap.five_survives(last, &captured));
    }

    #[test]
    fn taking_the_end_off_a_six_still_leaves_a_five() {
        let snap = snapshot(&[
            ((5, 5), Color::Black),
            ((5, 3), Color::White),
            ((0, 4), Color::Black),
            ((1, 4), Color::Black),
            ((2, 4), Color::Black),
            ((3, 4), Color::Black),
            ((4, 4), Color::Black),
            ((5, 4), Color::Black),
        ]);
        let last = snap.last.unwrap();
        let captured = [at(5, 5), at(5, 4)];

        assert!(snap.five_survives(last, &captured));
    }

    #[test]
    fn steps_do_not_wrap_around_the_edges() {
        let snap = Snapshot::new(SIZE);
        let [
            up,
            up_right,
            right,
            down_right,
            down,
            down_left,
            left,
            up_left,
        ] = snap.directions();

        assert_eq!(snap.offset(at(8, 3), right), None);
        assert_eq!(snap.offset(at(8, 3), up_right), None);
        assert_eq!(snap.offset(at(8, 3), down_right), None);
        assert_eq!(snap.offset(at(0, 3), left), None);
        assert_eq!(snap.offset(at(0, 3), up_left), None);
        assert_eq!(snap.offset(at(0, 3), down_left), None);
        assert_eq!(snap.offset(at(3, 0), up), None);
        assert_eq!(snap.offset(at(3, 8), down), None);
        assert_eq!(snap.offset(at(3, 3), down_left), Some(at(2, 4)));
    }

    #[test]
    fn a_line_split_over_two_rows_is_not_a_five() {
        // the end of row 0 and the start of row 1 follow each other in the goban
        let snap = snapshot(&[
            ((6, 0), Color::Black),
            ((7, 0), Color::Black),
            ((8, 0), Color::Black),
            ((0, 1), Color::Black),
            ((1, 1), Color::Black),
        ]);

        assert!(!snap.last.unwrap().is_winning());
    }
}
