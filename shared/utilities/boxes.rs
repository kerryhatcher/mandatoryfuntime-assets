// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{outdoors::up, *};

pub fn paired(s: &mut Scene, at: Vec2) {
    s.shared_model("utilities/boxes/paired");
    for (x, wide) in [(-0.42, 0.5), (0.45, 0.62)] {
        s.mat(Mat::TowerWall).block(
            up(at + vec2(x, 0.12), 1.55),
            Vec3::X,
            Vec3::new(wide, 0.75, 0.32),
        );
        s.mat(Mat::Steel).block(
            up(at + vec2(x, 0.12), 1.94),
            Vec3::X,
            Vec3::new(wide + 0.06, 0.04, 0.38),
        );
    }
    s.mat(Mat::Steel).block(
        up(at + vec2(0.0, 0.16), 1.2),
        Vec3::X,
        Vec3::new(1.0, 0.06, 0.06),
    );
    s.mat(Mat::Steel).block(
        up(at + vec2(0.4, 0.2), 0.6),
        Vec3::X,
        Vec3::new(0.07, 1.2, 0.07),
    );
}
