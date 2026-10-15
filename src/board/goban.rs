use std::ops;

use crate::{board::Square, vec2::Vec2};

// FIXME: this could be optimized using only 2 bits per value
pub struct Goban<const N: usize>([[Square; N]; N]);

impl<const N: usize> Goban<N> {
    pub fn empty() -> Self {
        Self([[Square::Empty; _]; _])
    }

    pub fn iter(&self) -> Iter<'_, N> {
        Iter {
            goban: self,
            next: Vec2::new(0, 0),
        }
    }

    pub fn get(&self, pos: Vec2) -> Option<Square> {
        if pos.x >= N || pos.y >= N {
            return None;
        }
        Some(self[pos])
    }
}

pub struct Iter<'a, const N: usize> {
    goban: &'a Goban<N>,
    next: Vec2,
}

impl<const N: usize> Iterator for Iter<'_, N> {
    type Item = (Vec2, Square);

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
    type Output = Square;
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
    type Output = Square;
    fn index(&self, i: Vec2) -> &Self::Output {
        &self.0[i.y][i.x]
    }
}

impl<const N: usize> ops::IndexMut<Vec2> for Goban<N> {
    fn index_mut(&mut self, i: Vec2) -> &mut Self::Output {
        &mut self.0[i.y][i.x]
    }
}

pub enum AnyGoban {
    Goban9(Box<Goban<9>>),
    Goban13(Box<Goban<13>>),
    Goban15(Box<Goban<15>>),
    Goban19(Box<Goban<19>>),
}

impl ops::Index<usize> for AnyGoban {
    type Output = Square;
    fn index(&self, i: usize) -> &Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &goban[i],
            AnyGoban::Goban13(goban) => &goban[i],
            AnyGoban::Goban15(goban) => &goban[i],
            AnyGoban::Goban19(goban) => &goban[i],
        }
    }
}

impl ops::IndexMut<usize> for AnyGoban {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &mut goban[i],
            AnyGoban::Goban13(goban) => &mut goban[i],
            AnyGoban::Goban15(goban) => &mut goban[i],
            AnyGoban::Goban19(goban) => &mut goban[i],
        }
    }
}

impl ops::Index<Vec2> for AnyGoban {
    type Output = Square;
    fn index(&self, i: Vec2) -> &Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &goban[i],
            AnyGoban::Goban13(goban) => &goban[i],
            AnyGoban::Goban15(goban) => &goban[i],
            AnyGoban::Goban19(goban) => &goban[i],
        }
    }
}

impl ops::IndexMut<Vec2> for AnyGoban {
    fn index_mut(&mut self, i: Vec2) -> &mut Self::Output {
        match self {
            AnyGoban::Goban9(goban) => &mut goban[i],
            AnyGoban::Goban13(goban) => &mut goban[i],
            AnyGoban::Goban15(goban) => &mut goban[i],
            AnyGoban::Goban19(goban) => &mut goban[i],
        }
    }
}

impl AnyGoban {
    pub fn size(&self) -> usize {
        match self {
            Self::Goban9(_) => 9,
            Self::Goban13(_) => 13,
            Self::Goban15(_) => 15,
            Self::Goban19(_) => 19,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (Vec2, Square)> {
        match self {
            AnyGoban::Goban9(goban) => {
                Box::new(goban.iter()) as Box<dyn Iterator<Item = (Vec2, Square)>>
            }
            AnyGoban::Goban13(goban) => Box::new(goban.iter()),
            AnyGoban::Goban15(goban) => Box::new(goban.iter()),
            AnyGoban::Goban19(goban) => Box::new(goban.iter()),
        }
    }
}
