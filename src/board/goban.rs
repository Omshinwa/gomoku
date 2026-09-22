use std::ops;

use crate::{board::Stone, vec2::Vec2};

// FIXME: this could be optimized using only 2 bits per value
pub struct Goban<const N: usize>([[Stone; N]; N]);

impl<const N: usize> Goban<N> {
    pub fn empty() -> Self {
        Self([[Stone::Empty; _]; _])
    }

    pub fn iter(&self) -> Iter<'_, N> {
        Iter {
            goban: self,
            next: Vec2::new(0, 0),
        }
    }
}

pub struct Iter<'a, const N: usize> {
    goban: &'a Goban<N>,
    next: Vec2,
}

impl<const N: usize> Iterator for Iter<'_, N> {
    type Item = (Vec2, Stone);

    fn next(&mut self) -> Option<Self::Item> {
        if self.next.x == N {
            self.next.x = 0;
            self.next.y += 1;
        }
        if self.next.y == N {
            return None;
        }
        let current = self.next;
        self.next.x += 1;
        Some((current, self.goban[current]))
    }
}

impl<const N: usize> ops::Index<usize> for Goban<N> {
    type Output = Stone;
    fn index(&self, i: usize) -> &Self::Output {
        &self.0[i / N][i % N]
    }
}

impl<const N: usize> ops::IndexMut<usize> for Goban<N> {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.0[i / N][i % N]
    }
}

impl<const N: usize> ops::Index<Vec2> for Goban<N> {
    type Output = Stone;
    fn index(&self, i: Vec2) -> &Self::Output {
        &self.0[i.y][i.x]
    }
}

impl<const N: usize> ops::IndexMut<Vec2> for Goban<N> {
    fn index_mut(&mut self, i: Vec2) -> &mut Self::Output {
        &mut self.0[i.y][i.x]
    }
}
