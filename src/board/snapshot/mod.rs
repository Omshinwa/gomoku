mod legality;

use std::ops;

use crate::{
    board::{Color, game::STONES_PER_CAPTURE, snapshot::legality::DIRECTIONS},
    vec2::Vec2,
};

#[derive(Clone, Copy, Debug)]
pub struct Move {
    pos: Vec2,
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
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            snapshot: self,
            next: Default::default(),
        }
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

    /// Stones contiguous with `pos` along `dir`, treating `removed` as empty.
    fn run_len(&self, pos: Vec2, dir: (isize, isize), color: Color, removed: &[Vec2]) -> u8 {
        let mut len = 0;
        let mut cur = pos;
        while let Some(next) = self.offset(cur, dir) {
            if removed.contains(&next) || self[next] != Some(color) {
                break;
            }
            len += 1;
            cur = next;
        }
        len
    }

    /// Would the alignment through `last.pos` still be five if `removed` were
    /// taken off the board?
    ///
    /// Recomputed from the board rather than from [`Move::connections`], so a
    /// capture that takes the five maker itself needs no special case: the two
    /// sides then stop meeting, and only the longer of them can still be five.
    pub fn five_survives(&self, last: Move, color: Color, removed: &[Vec2]) -> bool {
        let maker_taken = removed.contains(&last.pos);
        (0..4).any(|i| {
            let (dx, dy) = DIRECTIONS[i];
            let before = self.run_len(last.pos, (dx, dy), color, removed);
            let after = self.run_len(last.pos, (-dx, -dy), color, removed);
            if maker_taken {
                before.max(after) >= 5
            } else {
                before + after + 1 >= 5
            }
        })
    }
}

pub struct Iter<'a> {
    snapshot: &'a Snapshot,
    next: Vec2,
}

impl Iterator for Iter<'_> {
    type Item = (Vec2, Option<Color>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.next.x == self.snapshot.size {
            self.next.x = 0;
            self.next.y += 1;
        }
        if self.next.y == self.snapshot.size {
            return None;
        }
        let current = self.next;
        self.next.x += 1;
        Some((
            current,
            self.snapshot.goban[current.y * self.snapshot.size + current.x],
        ))
    }
}

impl ops::Index<usize> for Snapshot {
    type Output = Option<Color>;
    fn index(&self, i: usize) -> &Self::Output {
        &self.goban[i]
    }
}

impl ops::IndexMut<usize> for Snapshot {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.goban[i]
    }
}

impl ops::Index<Vec2> for Snapshot {
    type Output = Option<Color>;
    fn index(&self, i: Vec2) -> &Self::Output {
        &self.goban[i.y * self.size + i.x]
    }
}

impl ops::IndexMut<Vec2> for Snapshot {
    fn index_mut(&mut self, i: Vec2) -> &mut Self::Output {
        &mut self.goban[i.y * self.size + i.x]
    }
}

impl Snapshot {
    pub fn is_move_legal(&mut self, pos: Vec2, color: Color) -> bool {
        // FIXME: improve
        self.legal_moves(color).contains(&pos)
    }

    fn compute_move(&self, pos: Vec2, color: Color) -> Move {
        Move {
            pos,
            connections: DIRECTIONS.map(|dir| {
                let mut len = 0;
                let mut cur = pos;
                while let Some(next) = self.offset(cur, dir)
                    && self[next] == Some(color)
                {
                    len += 1;
                    cur = next;
                }
                len
            }),
        }
    }

    pub fn play(&mut self, pos: Vec2, color: Color) {
        self.last = Some(self.compute_move(pos, color));
        let captures = self.get_captures(color, pos);
        // do the capture
        for d in captures.iter() {
            let mut pos_tmp = pos;
            for _ in 0..STONES_PER_CAPTURE {
                pos_tmp = self
                    .offset(pos_tmp, d)
                    .expect("capture direction was bounds-checked");
                self[pos_tmp] = None;
            }
            *self.captured_mut(color) += STONES_PER_CAPTURE as usize;
        }
        self[pos] = Some(color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(size: usize, moves: &[((usize, usize), Color)]) -> Snapshot {
        let mut snap = Snapshot::new(size);
        for &((x, y), color) in moves {
            snap.play(Vec2::new(x, y), color);
        }
        snap
    }

    fn five() -> Snapshot {
        snapshot(
            9,
            &[
                ((0, 4), Color::Black),
                ((1, 4), Color::Black),
                ((2, 4), Color::Black),
                ((3, 4), Color::Black),
                ((4, 4), Color::Black),
            ],
        )
    }

    #[test]
    fn a_five_survives_a_capture_elsewhere() {
        let snap = five();
        let last = snap.last.unwrap();

        assert!(snap.five_survives(last, Color::Black, &[Vec2::new(8, 8)]));
    }

    #[test]
    fn taking_the_five_maker_itself_breaks_the_five() {
        // black stone above the five maker, white behind it
        let snap = snapshot(
            9,
            &[
                ((4, 5), Color::Black),
                ((4, 3), Color::White),
                ((0, 4), Color::Black),
                ((1, 4), Color::Black),
                ((2, 4), Color::Black),
                ((3, 4), Color::Black),
                ((4, 4), Color::Black),
            ],
        );
        let last = snap.last.unwrap();
        let captured = [Vec2::new(4, 5), Vec2::new(4, 4)];

        assert!(!snap.five_survives(last, Color::Black, &captured));
    }

    #[test]
    fn taking_the_end_off_a_six_still_leaves_a_five() {
        let snap = snapshot(
            9,
            &[
                ((5, 5), Color::Black),
                ((5, 3), Color::White),
                ((0, 4), Color::Black),
                ((1, 4), Color::Black),
                ((2, 4), Color::Black),
                ((3, 4), Color::Black),
                ((4, 4), Color::Black),
                ((5, 4), Color::Black),
            ],
        );
        let last = snap.last.unwrap();
        let captured = [Vec2::new(5, 5), Vec2::new(5, 4)];

        assert!(snap.five_survives(last, Color::Black, &captured));
    }
}
