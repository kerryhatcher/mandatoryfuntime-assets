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
    // Lush broad-strapped crinum/daylily rosettes arching over the stream banks with winter yellow tips (IMG_6930, IMG_6963).
    for i in 0..76 {
        let turn = Vec2::from_angle(i as f32 * 2.4 + s.random());
        let foot = up(at + turn * 0.26 * s.random(), 0.0);
        let (long, bend, light) = (
            0.65 + 0.45 * s.random(),
            0.42 + 0.56 * s.random(),
            0.62 + 0.75 * s.random(),
        );
        let yellow = if s.random() < 0.32 { 2.05 } else { 1.0 };
        s.single(
            Mat::RealGrass,
            LinearRgba::rgb(
                0.065 * light * yellow * yellow,
                0.135 * light * yellow,
                0.025 * light,
            ),
            |batch| rough::blade(batch, foot, turn, long, 0.085, bend),
        );
    }
}
