//! The passage of logs, the round room with its clay floor, and the glass that keeps visitors off it.

use super::*;

/// Where the ground is cut away, with the floor there.
pub fn cuts() -> Vec<(Vec<[f32; 2]>, f32)> {
    let circle: Vec<_> = (0..20)
        .map(|i| Vec2::from_angle(0.1 + std::f32::consts::TAU * i as f32 / 20.0) * 6.95)
        .map(|p| [p.x, p.y])
        .collect();
    vec![
        (LODGE.outline(&circle), CLAY),
        (LODGE.plan([6.0, -0.82, 19.4, 0.82]), FLOOR),
    ]
}
