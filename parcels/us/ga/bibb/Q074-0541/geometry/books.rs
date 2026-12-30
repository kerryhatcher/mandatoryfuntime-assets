//! The room of the bookstore: green shelves round it, the counter, tables with books, and the corner for children.

use super::*;

pub const FLOORED: [f32; 4] = [15.0, 0.0, 21.25, 10.45];

/// A bookcase on a wall: from and to along it, on which side, and how deep.
#[derive(Clone, Copy)]
enum Against {
    West,
    East,
    Back,
}
