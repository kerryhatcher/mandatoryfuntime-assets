//! The skin of a vehicle: flat pieces, and outlines that are laid on them as seen from the side, the front or the back. So a window or a
//! stripe is cut out of the paint, and nothing lies in the same place as something else.

use crate::types::*;

/// Where an outline is seen from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    /// Both sides, as z and y.
    Sides,
    Left,
    Right,
    /// As x and y.
    Front,
    Back,
}

#[derive(Clone, Copy)]
pub struct Point {
    pub at: Vec3,
    pub normal: Vec3,
}

/// A flat convex piece of the skin.
pub type Piece = Vec<Point>;

/// A convex outline that is laid on the skin.
pub struct Patch<S>(pub View, pub Vec<[f32; 2]>, pub S);
