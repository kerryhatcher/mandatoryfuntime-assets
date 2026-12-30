// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
mod building;
mod yard;
use crate::{
    civic::{Frame, Model},
    outdoors::{shrub, up},
    shapes::{
        Ink::{C, M},
        *,
    },
    *,
};
pub fn collect(s: &mut Scene) {
    s.group("postal-garage");
    building::draw_blocks(s);
    building::draw(s);
    s.group("postal-yard");
    yard::draw(s);
    s.group("postal-yard-paths");
    yard::paint(s, IVec2::ZERO);
}
pub const FRAME: Frame = Frame {
    origin: Vec2::new(-1051.5, 447.0),
    u: Vec2::new(0.960_21, -0.279_28),
    v: Vec2::new(0.279_28, 0.960_21),
};
/// A box with its sides along the frame.
fn boxed(s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2]) {
    let p = FRAME.at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    block(
        s,
        paint,
        Vec3::new(p.x, (low + high) / 2.0, p.y),
        Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
        Vec3::new(u1 - u0, high - low, v1 - v0),
    );
}
