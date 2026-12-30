//! What is in the rooms, after the photos of 2003. Places are in pixels of the plan, as in `plan`.

use super::*;

/// A box: its rectangle on the plan, from and to over a floor, and its colour.
type Box = ([f32; 4], f32, [f32; 2], Ink);
