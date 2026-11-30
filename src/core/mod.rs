//! Platform-independent game logic. Nothing in here touches macroquad, so it is unit-testable
//! headless.

pub mod board;
pub mod deal;
pub mod game;
pub mod rng;
pub mod score;
pub mod shape;

pub use board::{Board, Lines, SIZE};
pub use game::{Action, Event, Game, Phase, Stats, TRAY};
pub use shape::{Shape, ShapeId, SHAPES};
