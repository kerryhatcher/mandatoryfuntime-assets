//! What is in the rooms. The hall, the parlor and the upper hall are as in the photos of 1971; the rest is our own.

use super::*;

/// A box: `[u0, v0, u1, v1]`, the floor that it stands on, from and to over that, and its colour.
type Box = ([f32; 4], f32, [f32; 2], Ink);

/// Lamps under the ceilings: places, the ceiling, how strong, and their kind.
#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Plain,
    Crystal,
    Lantern,
}
