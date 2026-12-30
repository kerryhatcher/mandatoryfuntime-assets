//! What is in the rooms: the fireplaces and the furniture of the photos of 1974, when the house was a community centre, and
//! fittings of our own in the kitchen and the baths.

use super::*;

/// A box: `[u0, v0, u1, v1]`, from and to over the floor, and its colour.
type Box = ([f32; 4], [f32; 2], Ink);
