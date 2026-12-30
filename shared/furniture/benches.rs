// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{outdoors::up, *};

/// A bench of slats on iron legs. `out` is the way that a sitter looks.
pub fn slatted(s: &mut Scene, at: Vec2, out: Vec2, mat: Mat) {
    s.shared_model("furniture/benches/slatted");
    let out = out.normalize();
    let side = out.perp();
    let (level, base) = (Vec3::new(side.x, 0.0, side.y), up(at, 0.0));
    let forward = Vec3::new(out.x, 0.0, out.y);
    for i in 0..4 {
        s.mat(mat).block(
            base + forward * (i as f32 * 0.12 - 0.12) + Vec3::Y * 0.44,
            level,
            Vec3::new(1.6, 0.04, 0.09),
        );
    }
    for i in 0..3 {
        s.mat(mat).block(
            base - forward * (0.24 + i as f32 * 0.02) + Vec3::Y * (0.58 + i as f32 * 0.14),
            level,
            Vec3::new(1.6, 0.1, 0.04),
        );
    }
    for end in [-0.72, 0.72] {
        s.mat(Mat::Metal).block(
            base + level * end + Vec3::Y * 0.2,
            level,
            Vec3::new(0.06, 0.45, 0.46),
        );
        s.mat(Mat::Metal).block(
            base + level * end - forward * 0.27 + Vec3::Y * 0.5,
            level,
            Vec3::new(0.06, 0.85, 0.05),
        );
    }
}

/// What a bench takes up.
pub fn plan(at: Vec2, out: Vec2) -> Vec<[f32; 2]> {
    let side = out.normalize().perp();
    wound(Model::band(at - side * 0.8, at + side * 0.8, 0.55))
}
