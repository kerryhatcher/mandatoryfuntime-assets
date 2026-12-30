//! Seating, tables and fittings for porches and public spaces.

use glam::{Vec2, Vec3};

use super::kit::Model;
use crate::city::{Mat, Scene};

/// A rectangle that is turned to `ahead`: from and to along it, then from and to on its left.
pub fn turned(at: Vec2, ahead: Vec2, [a0, b0, a1, b1]: [f32; 4]) -> Vec<[f32; 2]> {
    let side = ahead.perp();
    [(a0, b0), (a1, b0), (a1, b1), (a0, b1)]
        .map(|(a, b)| (at + ahead * a + side * b).into())
        .to_vec()
}

/// A plain chair with a back.
pub fn chair(m: &mut Model, at: Vec2, ahead: Vec2, y: f32, seat: Mat, frame: Mat) {
    m.solid(seat, turned(at, ahead, [-0.2, -0.2, 0.2, 0.2]), y + 0.43, y + 0.48);
    for (a, b) in [(-0.18, -0.18), (0.18, -0.18), (0.18, 0.18), (-0.18, 0.18)] {
        m.show(
            frame,
            turned(at, ahead, [a - 0.015, b - 0.015, a + 0.015, b + 0.015]),
            y,
            y + 0.43,
        );
    }
    for b in [-0.18, -0.06, 0.06, 0.18] {
        m.show(
            frame,
            turned(at, ahead, [-0.21, b - 0.012, -0.185, b + 0.012]),
            y + 0.48,
            y + 0.86,
        );
    }
    m.solid(frame, turned(at, ahead, [-0.215, -0.2, -0.18, 0.2]), y + 0.86, y + 0.92);
}

/// A table with its top at the usual height, on two posts. `size` is along `along`, then across it.
pub fn table(m: &mut Model, at: Vec2, along: Vec2, size: Vec2, y: f32, top: Mat, frame: Mat) {
    let h = size / 2.0;
    m.solid(top, turned(at, along, [-h.x, -h.y, h.x, h.y]), y + 0.71, y + 0.75);
    let ends: &[f32] = if size.x > 1.1 { &[-1.0, 1.0] } else { &[0.0] };
    for end in ends {
        let a = end * (h.x - 0.25);
        m.show(
            frame,
            turned(at, along, [a - 0.035, -0.035, a + 0.035, 0.035]),
            y + 0.04,
            y + 0.71,
        );
        m.show(
            frame,
            turned(at, along, [a - 0.03, 0.12 - h.y, a + 0.03, h.y - 0.12]),
            y,
            y + 0.04,
        );
    }
}

/// A ceiling fan with five blades, hung from `top`.
pub fn fan(s: &mut Scene, at: Vec2, top: f32, mat: Mat) {
    let p = |y: f32| Vec3::new(at.x, y, at.y);
    s.mat(mat).block(p(top - 0.12), Vec3::X, Vec3::new(0.03, 0.24, 0.03));
    s.mat(mat).block(p(top - 0.28), Vec3::X, Vec3::new(0.2, 0.1, 0.2));
    for i in 0..5 {
        let way = Vec2::from_angle(0.3 + i as f32 * std::f32::consts::TAU / 5.0);
        let along = Vec3::new(way.x, 0.0, way.y);
        s.mat(mat)
            .block(p(top - 0.27) + along * 0.38, along, Vec3::new(0.56, 0.012, 0.12));
    }
}
