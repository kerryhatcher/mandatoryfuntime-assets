//! The shop: candy along the western wall, the counter with the ice cream across the back, a party room behind glass, and
//! tables with pink chairs. It is painted in colours that no material has, so most of it is made of [`Part`]s.

use super::*;

/// A box over the plan `[u0, v0, u1, v1]` between two heights, and whether people walk into it.
struct Part {
    ink: Ink,
    plan: [f32; 4],
    y: [f32; 2],
    solid: bool,
}
