//! A climbing wall: large flat panels at many angles in four paints, with holds bolted all over them.

use super::*;

/// Numbers that are the same each time, so that the walls are.
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}
