//! The stairs: the great one of dark carved wood, the ones below and above it, and the round one that climbs through the cupola.

use super::*;

/// A straight flight: its foot, its head and how wide it is.
struct Flight {
    foot: [f32; 2],
    head: [f32; 2],
    wide: f32,
    y: [f32; 2],
    mat: Mat,
    /// Whether one can go under it.
    free: bool,
    /// Which of its sides have a rail, to the lower and to the higher x, and whether what is under it on that side is closed.
    rails: [Option<bool>; 2],
}
