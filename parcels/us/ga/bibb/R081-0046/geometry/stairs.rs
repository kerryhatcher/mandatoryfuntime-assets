//! A stair that turns back at a landing halfway up each storey. Every storey starts from the corridor's end.

use super::*;

pub struct Stair {
    pub frame: Frame,
    /// The inner faces of its two long walls.
    pub sides: [f32; 2],
    /// Along it: the corridor's end, where the flights start and end, and the far wall.
    pub along: [f32; 4],
}
