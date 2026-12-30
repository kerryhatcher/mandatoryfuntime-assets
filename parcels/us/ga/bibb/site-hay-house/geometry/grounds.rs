//! The planting, the drive round the lawn, and the fountain behind the house.

use super::*;

/// The fountain in the garden, and how far out its rim is.
const FOUNTAIN: (Vec2, f32) = (vec2(-534.6, 87.4), 3.3);
/// Shrubs by the house, as in the photos: place and size.
const SHRUBS: [(Vec2, f32); 9] = [
    (vec2(-555.6, 41.6), 1.7),
    (vec2(-554.6, 46.2), 1.2),
    (vec2(-554.0, 50.6), 1.3),
    (vec2(-553.2, 58.6), 0.8),
    (vec2(-546.6, 60.6), 0.9),
    (vec2(-546.4, 71.0), 0.9),
    (vec2(-577.6, 43.4), 0.8),
    (vec2(-579.8, 45.2), 0.9),
    (vec2(-533.0, 33.0), 1.3),
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Mulch, &rect([-557.6, 47.8, -552.0, 60.8]), 1);
    s.lay(tile, Mat::Mulch, &rect([-548.4, 58.6, -544.6, 72.4]), 1);
    // The walk of stone to the back, and the bricks behind the glazed porch.
    s.lay(tile, Mat::Stone, &rect([-574.0, 72.2, -572.7, 78.2]), 2);
    for x in [-574.12, -572.58] {
        s.lay(tile, Mat::RedPaver, &rect([x - 0.1, 72.2, x + 0.1, 78.2]), 2);
    }
    s.lay(
        tile,
        Mat::RedPaver,
        &[
            [-567.6, 72.4],
            [-567.8, 76.0],
            [-569.4, 78.2],
            [-563.6, 78.2],
            [-563.6, 76.4],
            [-561.8, 76.4],
            [-561.8, 72.4],
        ],
        2,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &[
            [-590.8, 71.6],
            [-588.4, 71.2],
            [-587.0, 73.4],
            [-588.6, 76.0],
            [-587.0, 78.0],
            [-590.2, 79.8],
        ],
        1,
    );
    s.lay(tile, Mat::Concrete, &round(FOUNTAIN.0, FOUNTAIN.1 + 0.7, 20), 1);
}

pub fn draw(s: &mut Scene) {
    for (p, size) in SHRUBS {
        shrub(s, p, size, Mat::DarkLeaf);
    }
    let (at, r) = FOUNTAIN;
    let y = (0..8)
        .map(|i| i as f32 * FRAC_PI_4)
        .map(|a| map::ground(at + Vec2::from_angle(a) * r))
        .fold(f32::MIN, f32::max);
    lathe(
        s,
        C(0xc9c3b4),
        at.into(),
        &[
            (y - 1.0, r),
            (y + 0.45, r),
            (y + 0.5, r + 0.08),
            (y + 0.6, r + 0.08),
            (y + 0.6, r - 0.3),
        ],
        20,
        0.0,
    );
    s.mat(Mat::Water)
        .block(up(at, 0.0).with_y(y + 0.55), Vec3::X, Vec3::new(r * 1.2, 0.02, r * 1.2));
    lathe(
        s,
        C(0xc9c3b4),
        at.into(),
        &[
            (y + 0.5, 0.35),
            (y + 0.9, 0.2),
            (y + 1.3, 0.2),
            (y + 1.35, 0.4),
            (y + 1.55, 0.95),
            (y + 1.62, 0.95),
            (y + 1.62, 0.18),
            (y + 2.2, 0.12),
            (y + 2.25, 0.35),
            (y + 2.35, 0.4),
            (y + 2.4, 0.05),
        ],
        14,
        0.0,
    );
}
