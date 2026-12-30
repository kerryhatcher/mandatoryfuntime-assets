// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{outdoors::up, *};

pub fn acorn(s: &mut Scene, at: Vec2) {
    s.shared_model("lighting/posts/acorn");
    let batch = s.mat(Mat::Charcoal);
    batch.block(up(at, 0.3), Vec3::X, Vec3::new(0.3, 0.7, 0.3));
    batch.block(up(at, 1.75), Vec3::X, Vec3::new(0.11, 3.0, 0.11));
    batch.block(up(at, 3.27), Vec3::X, Vec3::new(0.24, 0.1, 0.24));
    batch.cone(up(at, 3.8), 0.12, 0.16);
    s.mat(Mat::LampWhite)
        .tuft(up(at, 3.56), Vec3::new(0.19, 0.27, 0.19));
}
