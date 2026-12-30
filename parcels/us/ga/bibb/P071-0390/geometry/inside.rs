//! What is in the rooms. The hall across the house and the parlor are as in the photos of 1971; the rest is our own.

use super::*;

/// A box: `[u0, v0, u1, v1]`, from and to over the floor, and its colour.
type Box = ([f32; 4], [f32; 2], Ink);

/// Lamps under the ceilings: places, how strong, and their kind.
#[derive(Clone, Copy, PartialEq)]
enum Lamp {
    Plain,
    /// Gilt arms with candles, as in the parlor.
    Candles,
    /// A gilt bowl with leaves on three chains, as in the hall across the house.
    Bowl,
}
