//! What is in the rooms: the built-in cupboards of the plan, what the photo of the dining room shows, and furniture of our own.

use super::*;

/// A box: `[u0, v0, u1, v1]`, from and to over the floor, and its colour.
type Box = ([f32; 4], [f32; 2], Ink);

/// A fern in a pot.
pub fn fern(s: &mut Scene, p: Vec2, y: f32, size: f32) {
    let q = p.to_array();
    lathe(
        s,
        C(0x9a5a40),
        q,
        &[
            (y + 0.012, size * 0.28),
            (y + size * 0.6, size * 0.4),
            (y + size * 0.62, size * 0.36),
        ],
        12,
        0.0,
    );
    fronds(s, Vec3::new(p.x, y + size * 0.6, p.y), size);
}

/// Its leaves, that hang over.
pub fn fronds(s: &mut Scene, foot: Vec3, size: f32) {
    for i in 0..18 {
        let turn = i as f32 * 2.4;
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let middle = foot + (out * (0.35 + 0.05 * (i % 4) as f32) + Vec3::Y * (0.55 + 0.12 * (i % 3) as f32)) * size;
        let tip = foot + (out * 0.8 + Vec3::Y * (0.1 + 0.15 * (i % 3) as f32)) * size;
        let wide = out.cross(Vec3::Y) * size * 0.1;
        for way in [500.0, -500.0] {
            sheet3(
                s,
                M(Mat::FreshLeaf),
                &[foot, middle - wide, tip, middle + wide],
                foot + Vec3::Y * way,
            );
        }
    }
}
