//! Platform-independent game logic. Nothing in here touches macroquad, so it is unit-testable
//! headless.

pub mod board;
pub mod deal;
pub mod rng;
pub mod shape;

pub use board::{Board, Lines, SIZE};
pub use shape::{Shape, ShapeId, SHAPES};
