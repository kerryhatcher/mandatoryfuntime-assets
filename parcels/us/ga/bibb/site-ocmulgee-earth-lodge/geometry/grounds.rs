//! The mound itself, the walk to it, and the meadow round it.

use super::*;
use crate::city::world::parcels::ocmulgee_visitor_center::board;

/// The ground from lidar, every five metres from `CORNER`.
#[rustfmt::skip]
const HEIGHTS: [[f32; 17]; 16] = [
    [6.23, 5.64, 5.32, 5.14, 4.98, 4.80, 4.62, 4.41, 4.32, 4.18, 3.96, 3.88, 3.55, 3.45, 3.56, 3.34, 3.15],
    [6.65, 6.00, 5.73, 5.46, 5.43, 5.19, 5.02, 4.88, 4.72, 4.65, 4.45, 4.30, 4.07, 3.87, 3.86, 3.72, 3.56],
    [6.98, 6.26, 6.08, 5.91, 5.80, 5.71, 5.47, 5.32, 5.13, 5.09, 4.95, 4.79, 4.48, 4.36, 4.34, 4.16, 3.93],
    [7.03, 6.63, 6.39, 6.34, 6.15, 6.12, 5.90, 5.72, 5.57, 5.59, 5.32, 5.07, 4.96, 4.90, 4.80, 4.51, 4.25],
    [7.10, 6.81, 6.74, 6.59, 6.45, 6.42, 6.27, 6.12, 6.13, 6.06, 5.92, 5.60, 5.37, 5.22, 5.13, 4.95, 4.67],
    [7.21, 6.95, 6.75, 6.61, 6.76, 6.66, 6.54, 6.50, 6.44, 6.37, 6.35, 6.07, 5.69, 5.56, 5.34, 5.17, 5.01],
    [7.31, 7.08, 6.94, 6.88, 6.71, 6.64, 6.60, 6.48, 6.49, 6.48, 6.46, 6.35, 5.99, 5.80, 5.60, 5.41, 5.19],
    [7.37, 7.24, 7.12, 7.02, 6.88, 6.82, 6.77, 7.05, 7.41, 7.41, 7.06, 6.60, 6.36, 5.90, 5.87, 5.65, 5.34],
    [7.46, 7.40, 7.31, 7.14, 7.05, 7.01, 7.36, 8.19, 9.07, 9.12, 8.42, 7.56, 6.42, 6.22, 5.90, 5.76, 5.53],
    [7.49, 7.42, 7.36, 7.27, 7.16, 7.18, 7.98, 9.37, 10.65, 10.87, 9.72, 9.06, 6.51, 6.38, 6.05, 5.88, 5.69],
    [7.54, 7.39, 7.35, 7.30, 7.25, 7.28, 8.12, 9.69, 11.31, 11.67, 9.94, 8.31, 6.81, 6.42, 6.20, 5.95, 5.80],
    [7.40, 7.35, 7.33, 7.31, 7.31, 7.34, 7.81, 9.12, 10.07, 10.14, 9.14, 7.79, 6.66, 6.42, 6.24, 6.04, 5.88],
    [7.27, 7.23, 7.22, 7.32, 7.36, 7.43, 7.47, 8.02, 8.47, 8.53, 7.96, 7.13, 6.65, 6.45, 6.27, 6.10, 5.88],
    [7.15, 7.15, 7.25, 7.35, 7.39, 7.39, 7.41, 7.45, 7.51, 7.41, 7.10, 6.87, 6.71, 6.43, 6.26, 6.17, 5.98],
    [7.10, 7.23, 7.40, 7.40, 7.38, 7.38, 7.41, 7.39, 7.29, 7.18, 7.00, 6.80, 6.61, 6.46, 6.25, 6.29, 6.08],
    [7.27, 7.26, 7.22, 7.28, 7.31, 7.37, 7.38, 7.38, 7.36, 7.24, 7.04, 6.90, 6.68, 6.53, 6.37, 6.34, 6.19],
];
const CORNER: Vec2 = Vec2::new(1515.0, -1600.0);

/// The lines that the surface of the mound is measured on, and its height where they cross: a row for each `u`.
const US: [f32; 17] = [
    -19.0, -16.0, -13.0, -10.0, -7.0, -4.5, -2.0, 0.0, 2.0, 4.5, 7.0, 10.0, 12.0, MOUTH, 15.2, 17.0, 19.5,
];
const VS: [f32; 16] = [
    -19.0, -15.5, -12.0, -9.0, -6.0, -3.5, -2.0, -0.8, 0.8, 2.0, 3.5, 6.0, 9.0, 12.0, 15.5, 19.0,
];
#[rustfmt::skip]
const MOUND: [[f32; 16]; 17] = [
    [7.38, 7.41, 7.40, 7.43, 7.44, 7.43, 7.36, 7.36, 7.34, 7.33, 7.28, 7.26, 7.23, 7.15, 7.12, 7.06],
    [7.40, 7.40, 7.41, 7.43, 7.44, 7.43, 7.42, 7.39, 7.39, 7.36, 7.32, 7.28, 7.21, 7.14, 7.04, 6.97],
    [7.37, 7.37, 7.43, 7.55, 7.75, 7.84, 7.85, 7.96, 7.94, 7.87, 7.76, 7.57, 7.32, 7.13, 7.01, 6.88],
    [7.29, 7.33, 7.57, 7.94, 8.25, 8.68, 8.88, 8.93, 8.88, 8.78, 8.67, 8.33, 7.86, 7.34, 6.97, 6.84],
    [7.25, 7.35, 7.83, 8.41, 8.95, 9.48, 9.73, 9.83, 9.79, 9.71, 9.55, 9.18, 8.41, 7.69, 7.02, 6.76],
    [7.17, 7.41, 7.98, 8.73, 9.45, 10.14, 10.43, 10.57, 10.59, 10.48, 10.24, 9.70, 8.85, 7.91, 7.10, 6.70],
    [7.10, 7.41, 8.19, 9.06, 10.02, 10.82, 11.23, 11.41, 11.44, 11.26, 10.89, 10.09, 9.11, 8.08, 7.15, 6.65],
    [7.04, 7.34, 8.26, 9.21, 10.24, 11.12, 11.70, 12.00, 12.05, 11.73, 11.20, 10.26, 9.22, 8.13, 7.11, 6.59],
    [6.97, 7.31, 8.26, 9.25, 10.23, 11.09, 11.63, 11.98, 11.94, 11.64, 11.14, 10.28, 9.22, 8.13, 7.08, 6.53],
    [6.95, 7.22, 8.14, 9.02, 9.88, 10.58, 10.96, 11.14, 11.16, 10.97, 10.63, 9.90, 8.98, 7.97, 6.99, 6.49],
    [6.82, 7.07, 7.81, 8.55, 9.30, 9.93, 10.15, 10.23, 10.26, 10.11, 9.90, 9.32, 8.51, 7.60, 6.85, 6.42],
    [6.74, 6.79, 7.31, 7.97, 8.61, 9.07, 9.45, 9.59, 9.52, 9.34, 9.07, 8.51, 7.82, 7.15, 6.59, 6.42],
    [6.65, 6.65, 6.98, 7.52, 8.08, 8.63, 9.06, 9.39, 9.29, 8.90, 8.55, 8.02, 7.39, 6.86, 6.52, 6.41],
    [6.57, 6.62, 6.71, 7.11, 7.63, 8.12, 8.55, 9.00, 8.95, 8.50, 8.10, 7.57, 7.01, 6.68, 6.44, 6.40],
    [6.53, 6.58, 6.55, 6.86, 7.35, 7.70, 7.45, 7.00, 7.00, 7.75, 7.65, 7.25, 6.84, 6.58, 6.43, 6.43],
    [6.42, 6.49, 6.52, 6.52, 6.75, 6.90, 6.62, 6.44, 6.44, 6.95, 7.00, 6.80, 6.60, 6.45, 6.39, 6.32],
    [6.32, 6.36, 6.43, 6.45, 6.42, 6.41, 6.41, 6.42, 6.42, 6.41, 6.47, 6.44, 6.42, 6.36, 6.25, 6.27],
];

/// The flat pieces of the mound's surface, which has a gap before the entrance.
pub fn faces() -> &'static [[Vec3; 3]] {
    static FACES: LazyLock<Vec<[Vec3; 3]>> = LazyLock::new(|| {
        let at = |i: usize, j: usize| {
            // The rim goes a little into the ground.
            let edge = vec2(US[i], VS[j]).length() > 19.0;
            LODGE.p3(US[i], MOUND[i][j] - if edge { 0.12 } else { 0.0 }, VS[j])
        };
        let mut all = Vec::new();
        for i in 1..US.len() {
            for j in 1..VS.len() {
                let near = [US[i - 1], US[i]]
                    .map(f32::abs)
                    .into_iter()
                    .fold(f32::MAX, f32::min)
                    .hypot([VS[j - 1], VS[j]].map(f32::abs).into_iter().fold(f32::MAX, f32::min));
                if near > 18.6 || (US[i] > MOUTH && VS[j].abs() < 1.0 && VS[j - 1].abs() < 1.0) {
                    continue;
                }
                let [a, b, c, d] = [at(i - 1, j - 1), at(i, j - 1), at(i, j), at(i - 1, j)];
                // Along the slope, so that the cone stays round.
                all.extend(if (US[i] > 0.0) == (VS[j] > 0.0) {
                    [[a, b, c], [a, c, d]]
                } else {
                    [[a, b, d], [b, c, d]]
                });
            }
        }
        all
    });
    &FACES
}

/// What one walks on where a piece of the surface is.
pub fn floor(face: &[Vec3; 3]) -> Floor {
    let [a, b, c] = *face;
    let up = (b - a).cross(c - a);
    Floor {
        plan: wound(face.iter().map(|p| [p.x, p.z]).collect()),
        at: a,
        slope: vec2(-up.x / up.y, -up.z / up.y),
        thick: 0.2,
    }
}

/// The height of the mound at a place on it.
fn surface(p: Vec2) -> f32 {
    faces()
        .iter()
        .map(floor)
        .find(|f| contains(&f.plan, p))
        .map_or_else(|| map::ground(p), |f| f.height(p))
}

/// The height of a point of the ground grid, which is `natural` away from here. It is lower under the mound.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let [u, v] = within(p).to_array();
    let deep = if u.hypot(v) > 18.0 {
        0.0
    } else if u > 8.0 && v.abs() < 6.0 {
        2.2
    } else {
        0.6
    };
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural) - deep
}

/// From the entrance out to the walk that comes round the mound.
fn apron() -> Vec<[f32; 2]> {
    LODGE.outline(&[
        [18.9, -1.0],
        [21.5, -3.6],
        [23.8, -4.5],
        [23.8, 5.5],
        [21.5, 4.0],
        [18.9, 1.0],
    ])
}

/// The mown ways through the meadow.
const MOWN: [(&[Vec2], f32); 3] = [
    (
        &[
            Vec2::new(1508.0, -1588.0),
            Vec2::new(1524.0, -1579.0),
            Vec2::new(1536.0, -1573.5),
            Vec2::new(1560.0, -1572.0),
        ],
        2.4,
    ),
    (
        &[
            Vec2::new(1500.0, -1520.6),
            Vec2::new(1516.1, -1518.3),
            Vec2::new(1531.3, -1517.4),
            Vec2::new(1543.5, -1515.6),
        ],
        3.0,
    ),
    (
        &[
            Vec2::new(1524.0, -1500.0),
            Vec2::new(1543.5, -1515.6),
            Vec2::new(1558.5, -1527.4),
            Vec2::new(1576.5, -1539.9),
            Vec2::new(1580.7, -1554.5),
            Vec2::new(1577.2, -1565.3),
            Vec2::new(1564.3, -1573.3),
            Vec2::new(1562.7, -1574.6),
            Vec2::new(1565.3, -1657.4),
        ],
        3.6,
    ),
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &apron(), 3);
}

/// The benches at the walk, with the way that each looks.
const BENCHES: [(Vec2, Vec2); 1] = [(Vec2::new(1568.6, -1535.6), Vec2::new(0.55, 0.83))];
/// The boards that tell about the lodge, with the way that a reader looks.
const BOARDS: [(Vec2, Vec2); 2] = [
    (Vec2::new(1582.0, -1563.6), Vec2::new(1.0, -0.4)),
    (Vec2::new(1579.4, -1567.4), Vec2::new(0.8, -0.7)),
];
const CABINET: Vec2 = Vec2::new(1540.6, -1568.0);

pub fn draw(s: &mut Scene) {
    for face in faces() {
        sheet3(s, M(Mat::Lawn), face, face[0] + Vec3::Y * 100.0);
    }
    // The bare earth at both sides of the gap before the entrance.
    for side in [-1.0f32, 1.0] {
        let v = side * 0.8;
        let j = if side < 0.0 { 7 } else { 8 };
        for i in 14..16 {
            let corners = [(i - 1, true), (i, true), (i, false), (i - 1, false)]
                .map(|(i, up)| LODGE.p3(US[i], if up { MOUND[i][j] } else { FLOOR - 0.1 }, v));
            sheet3(s, C(0x7a4a30), &corners, LODGE.p3(16.0, 7.0, 0.0));
        }
    }
    // The two frames over the shafts for air.
    for (p, ink) in [
        (vec2(1550.5, -1542.5), C(0x25282a)),
        (vec2(1555.0, -1543.0), C(0xa8823f)),
    ] {
        let y = surface(p);
        block(
            s,
            C(0x8c8a84),
            vec3(p.x, y, p.y),
            LODGE.turned(Vec2::X),
            vec3(1.3, 0.5, 1.1),
        );
        block(
            s,
            ink,
            vec3(p.x, y + 0.26, p.y),
            LODGE.turned(Vec2::X),
            vec3(1.14, 0.06, 0.94),
        );
    }
    let y = map::ground(CABINET);
    block(
        s,
        C(0x8d938a),
        vec3(CABINET.x, y + 0.4, CABINET.y),
        Vec3::X,
        vec3(1.1, 0.9, 0.8),
    );
    for (p, out) in BENCHES {
        outdoors::bench(s, p, out, Mat::Pine);
    }
    for (p, look) in BOARDS {
        board(s, p, look);
    }
    meadow(s);
}

/// The tall grass, which is only mown along the walks and round the mound.
fn meadow(s: &mut Scene) {
    let mut dice = Dice(4117);
    for i in 0..58 {
        for j in 0..55 {
            let p = vec2(
                1508.0 + 1.5 * (i as f32 + dice.roll()),
                -1602.0 + 1.5 * (j as f32 + dice.roll()),
            );
            let (high, turn) = (0.45 + 0.45 * dice.roll(), dice.roll() * 3.0);
            if within(p).length() < 24.0
                || super::super::ocmulgee_cornfield_mound::short(p)
                || p.x > 1594.0 - (p.y + 1560.0).max(0.0) * 0.5
                || p.y > -1520.0
                || MOWN
                    .iter()
                    .any(|(line, wide)| outdoors::from_line(p, line) < wide + 0.4)
            {
                continue;
            }
            let ink = [C(0x8a7d4e), C(0x9b8b58), C(0x766f43), C(0x6f7440)][(i * 7 + j * 3) % 4];
            tuft(s, p, high, turn, ink);
        }
    }
}

/// A tuft of tall grass.
pub use crate::city::world::outdoors::tuft;
