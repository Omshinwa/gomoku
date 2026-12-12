mod game;
mod gps;
mod snapshot;
mod stone;

pub use game::Game;
pub use snapshot::Snapshot;
pub use stone::Color;

/// A square of the goban, numbered row by row: `y * size + x`.
pub type Pos = usize;
