//! What stands and hangs in the rooms. Each piece is a model of its own in a file of its own here, drawn after the photos of it,
//! and this file says where each stands. They are only for this house: no other place may borrow them unless its pieces are
//! known to be the same.
//!
//! A piece is drawn on a face: `u` to the right, `y` up from the floor, and `d` out into the room.

use super::*;

type Drawing = fn(&mut Scene, Face);

/// A piece, the room and the side of it that it stands against, where along that side, how far out its own face is, and
/// what a player feels: from and to along the face, from and to out of it, and how high.
struct Piece {
    draw: fn(&mut Scene, Face),
    room: usize,
    side: usize,
    at: f32,
    off: f32,
    felt: [f32; 5],
}
