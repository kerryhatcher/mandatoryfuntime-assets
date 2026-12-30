//! What is in the rooms of the school of 1930. The lobby and the hall with the stage follow photos; the apartments are our own.

use super::*;

/// An apartment: its corner at the left end of the wall with the door, the way along that wall and the way in from it, how wide it is, and
/// the height of its floor.
struct Flat {
    site: &'static Site,
    corner: [f32; 2],
    along: [f32; 2],
    into: [f32; 2],
    wide: f32,
    y: f32,
}
