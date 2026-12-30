// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{outdoors::up, *};

use super::trees::crown;
pub fn shrub(s: &mut Scene, at: Vec2, size: f32) {
    s.shared_model("vegetation/plants/shrub");
    crown(
        s,
        up(at, size * 0.55),
        Vec3::new(size, size * 0.85, size),
        0,
        (size * size * 900.0) as usize,
        0.075,
    );
}

pub fn lilies(s: &mut Scene, at: Vec2) {
    s.shared_model("vegetation/plants/lilies");
    // Large clumps whose long leaves hang over to the ground, and are yellow at the end of the year.
    for i in 0..64 {
        let turn = Vec2::from_angle(i as f32 * 2.4 + s.random());
        let foot = up(at + turn * 0.22 * s.random(), 0.0);
        let (long, bend, light) = (
            0.6 + 0.4 * s.random(),
            0.35 + 0.62 * s.random(),
            0.6 + 0.8 * s.random(),
        );
        let yellow = if s.random() < 0.3 { 2.2 } else { 1.0 };
        s.single(
            Mat::RealGrass,
            LinearRgba::rgb(
                0.06 * light * yellow * yellow,
                0.12 * light * yellow,
                0.026 * light,
            ),
            |batch| rough::blade(batch, foot, turn, long, 0.045, bend),
        );
    }
}
