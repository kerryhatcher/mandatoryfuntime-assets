// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! Replacement play frame. County plan K1.0 and 2026 aerial, see notes/tattnall-square-park.md.
//! Heights between the two platforms, rail details and colors are estimates.
use super::*;
use crate::city::world::kit::Frame;
const SITE: Frame = Frame {
    origin: vec2(-1048.35, 1480.1),
    u: vec2(0.965926, -0.258819),
    v: vec2(0.258819, 0.965926),
};

pub(super) fn draw(s: &mut Scene) {
    crate::city::world::play_frame::draw(s, SITE);
}
