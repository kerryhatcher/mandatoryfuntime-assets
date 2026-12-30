//! The grounds: the lawns with their pines, the plaza at the front, the patio and the yards that lie as low as the lower floor with
//! the walls that hold the ground round them, the walks, the hedges and the flag.

use super::*;
use crate::city::world::parcels::fort_hawkins::grounds::flag;
use outdoors::{pieces, post_plan, shrub};

pub const SUNK: [[f32; 2]; 4] = [[-19.5, 7.3], [-13.7, 7.3], [-13.7, 13.0], [-19.5, 13.0]];
pub const SUNK_FLOOR: f32 = 6.05;
pub const COURT: [[f32; 2]; 5] = [
    [-36.5, -2.7],
    [-44.6, -2.7],
    [-44.6, -20.0],
    [-26.3, -20.0],
    [-26.3, -13.0],
];
pub const COURT_FLOOR: f32 = 6.0;
pub const PATIO: [[f32; 2]; 6] = [
    [-11.3, -13.2],
    [-3.4, -13.2],
    [-3.1, -17.4],
    [-2.6, -29.4],
    [-8.7, -29.4],
    [-11.2, -18.8],
];
pub const PATIO_FLOOR: f32 = 6.08;
/// The walls that hold the ground: a line of `[u, v]`, how high it stands over the ground behind, which side that is on, and how
/// thick it is.
const BANKS: [(&[[f32; 2]], f32, f32); 5] = [
    (
        &[[-37.38, -2.6], [-44.7, -2.6], [-44.7, -11.5], [-46.3, -13.6]],
        0.45,
        1.0,
    ),
    (&[[-11.38, -13.35], [-11.28, -18.8], [-8.78, -29.4]], 0.42, 1.0),
    (&[[-2.5, -29.4], [-3.0, -17.4], [-3.3, -13.35]], 0.42, 1.0),
    (&[[-13.62, 11.65], [-13.62, 7.45]], 0.5, -1.0),
    (&[[-13.62, 13.08], [-19.35, 13.08]], 0.5, -1.0),
];

/// The ground from lidar, with what it would be under the building from the ground round that: every five metres from `CORNER`.
#[rustfmt::skip]
const HEIGHTS: [[f32; 17]; 14] = [
    [9.78, 9.82, 9.76, 9.73, 9.78, 9.67, 9.63, 9.57, 9.46, 9.42, 9.36, 9.39, 9.40, 9.46, 9.37, 9.20, 9.17],
    [9.38, 9.43, 9.40, 9.39, 9.44, 9.44, 9.35, 9.27, 9.21, 9.11, 9.06, 9.08, 9.08, 9.19, 9.13, 8.99, 8.90],
    [9.09, 9.15, 9.17, 9.12, 9.10, 9.07, 9.06, 8.97, 8.94, 8.85, 8.76, 8.77, 8.79, 8.88, 8.89, 8.76, 8.69],
    [8.74, 8.74, 8.82, 8.74, 8.83, 8.87, 8.81, 8.78, 8.77, 8.67, 8.62, 8.60, 8.61, 8.58, 8.59, 8.51, 8.49],
    [8.31, 8.35, 8.42, 8.40, 8.68, 8.80, 8.87, 8.86, 8.77, 8.72, 8.65, 8.69, 8.69, 8.51, 8.31, 8.29, 8.34],
    [8.04, 7.99, 7.78, 8.13, 8.36, 8.36, 8.80, 8.85, 8.77, 8.73, 8.67, 8.70, 8.38, 8.42, 8.17, 8.13, 8.27],
    [7.65, 7.43, 7.48, 7.56, 8.12, 8.20, 8.24, 8.84, 8.77, 8.73, 8.68, 8.33, 8.32, 8.32, 8.19, 8.07, 8.09],
    [7.11, 7.25, 7.31, 7.39, 7.81, 8.15, 8.19, 8.40, 7.80, 7.10, 7.34, 8.16, 8.27, 8.29, 8.19, 8.04, 8.03],
    [6.61, 6.90, 6.48, 7.36, 7.37, 7.20, 6.81, 6.96, 7.00, 7.01, 7.15, 7.85, 8.19, 8.25, 8.18, 8.01, 7.98],
    [6.51, 6.09, 5.95, 5.95, 6.57, 6.01, 6.03, 6.23, 7.00, 7.01, 7.08, 7.56, 7.92, 8.13, 8.14, 7.96, 8.04],
    [6.04, 5.89, 5.95, 5.95, 5.95, 6.03, 6.03, 6.15, 6.97, 6.98, 7.08, 7.42, 7.69, 7.88, 8.00, 7.87, 7.77],
    [5.86, 5.80, 5.79, 5.87, 5.93, 6.03, 6.02, 6.18, 6.81, 6.79, 6.88, 7.07, 7.32, 7.53, 7.68, 7.87, 7.67],
    [5.39, 5.74, 5.78, 5.83, 5.89, 5.93, 5.99, 6.10, 6.05, 6.05, 6.44, 6.57, 6.75, 7.04, 7.25, 7.44, 7.63],
    [5.23, 5.27, 5.38, 5.45, 5.56, 5.61, 5.70, 5.79, 5.87, 5.90, 6.00, 6.09, 6.26, 6.55, 6.72, 6.90, 7.00],
];
const CORNER: Vec2 = Vec2::new(1520.0, -1800.0);

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
}

const PLAZA: [[f32; 2]; 4] = [
    [1585.4, -1774.6],
    [1592.4, -1774.4],
    [1592.2, -1757.0],
    [1586.2, -1757.0],
];
const WALKS: [(&[Vec2], f32); 3] = [
    (
        &[vec2(1570.35, -1748.6), vec2(1569.6, -1735.0), vec2(1567.4, -1697.0)],
        2.1,
    ),
    (
        &[
            vec2(1588.6, -1758.0),
            vec2(1587.0, -1753.0),
            vec2(1582.0, -1748.7),
            vec2(1576.0, -1746.5),
            vec2(1570.4, -1746.0),
        ],
        1.7,
    ),
    (
        &[vec2(1579.5, -1779.8), vec2(1591.0, -1778.6), vec2(1591.0, -1774.0)],
        1.4,
    ),
];
/// The place with six sides where a board tells of the park, and the seat at the walk to the lodge.
const BOARD: Vec2 = Vec2::new(1587.0, -1750.0);
const SEAT: Vec2 = Vec2::new(1565.8, -1716.2);
const FLAG: Vec2 = Vec2::new(1586.3, -1806.3);
/// Boards on slanting stands: the place, and the way that one looks at each.
const BOARDS: [(Vec2, Vec2); 2] = [(BOARD, vec2(0.3, 0.95)), (vec2(1572.0, -1741.5), vec2(-0.2, 1.0))];
/// The yard of the cooling units.
const UNITS: [f32; 4] = [-35.1, 5.0, -30.35, 15.6];

/// The part of the staff's court that is on the ground.
const LOT: [[f32; 2]; 5] = [
    [1519.0, -1753.6],
    [1541.8, -1749.0],
    [1541.8, -1740.0],
    [1522.6, -1740.0],
    [1522.6, -1746.0],
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &PLAZA, 2);
    s.lay(tile, Mat::Asphalt, &LOT, 2);
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::Concrete, line, wide, 3);
    }
    s.lay(tile, Mat::Concrete, &outdoors::round(BOARD, 2.6, 6), 4);
    s.lay(tile, Mat::Concrete, &outdoors::round(SEAT, 1.5, 4), 4);
    s.lay(tile, Mat::RedPaver, &outdoors::round(FLAG, 1.7, 4), 4);
    s.lay_path(
        tile,
        Mat::YellowPaint,
        &[vec2(1522.7, -1745.8), vec2(1522.7, -1740.2), vec2(1541.0, -1740.2)],
        0.14,
        5,
    );
    for z in [-1746.4, -1743.4] {
        s.lay_path(tile, Mat::WhitePaint, &[vec2(1536.4, z), vec2(1541.4, z)], 0.1, 5);
    }
    // Needles under the pines.
    for (x, z, r) in [
        (1516.0, -1790.0, 9.0),
        (1523.0, -1773.0, 6.0),
        (1509.0, -1757.0, 3.2),
        (1528.0, -1715.0, 7.0),
        (1546.0, -1808.0, 4.5),
        (1575.0, -1716.0, 4.0),
    ] {
        s.lay(tile, Mat::Mulch, &outdoors::round(vec2(x, z), r, 12), 1);
    }
}

/// The hedge that follows the terrace on both sides of the steps, and the bushes that stand alone: place and size.
fn shrubs() -> Vec<(Vec2, f32)> {
    let mut all = Vec::new();
    for sign in [1.0f32, -1.0] {
        for i in 0..11 {
            let a = (24.0 + 5.4 * i as f32).to_radians();
            all.push((HALL.at(3.6 + 9.5 * a.cos(), sign * (3.9 + 9.5 * a.sin())), 0.62));
        }
    }
    all.extend(
        [
            ([1567.9, -1746.0], 0.95),
            ([1572.0, -1744.6], 0.8),
            ([1567.0, -1734.6], 1.4),
            ([1572.6, -1749.6], 1.2),
        ]
        .map(|(p, size)| (Vec2::from(p), size)),
    );
    all.extend((0..6).map(|i| (HALL.at(-19.0 + 0.95 * i as f32, 14.1), 0.6)));
    all
}

/// The parts of the walls that hold the ground, each with its top.
fn banks() -> Vec<(Vec2, Vec2, f32)> {
    BANKS
        .iter()
        .flat_map(|(line, over, side)| {
            let line: Vec<_> = line.iter().map(|[u, v]| HALL.at(*u, *v)).collect();
            pieces(&line, 1.0).into_iter().map(move |(a, b)| {
                let d = (b - a).normalize();
                let behind = a.midpoint(b) + vec2(-d.y, d.x) * -side * 0.5;
                let other = a.midpoint(b) - vec2(-d.y, d.x) * -side * 0.5;
                (a, b, (map::ground(behind).max(map::ground(other)) + over).max(6.65))
            })
        })
        .collect()
}

pub fn build(m: &mut Model) {
    m.floor(HALL.outline(&SUNK), SUNK_FLOOR, 0.3, Mat::Concrete, Mat::Dirt);
    m.floor(HALL.outline(&COURT), COURT_FLOOR, 0.25, Mat::Asphalt, Mat::Dirt);
    m.floor(HALL.outline(&PATIO), PATIO_FLOOR, 0.3, Mat::RedPaver, Mat::Dirt);
    // The steps up out of the service court.
    let head = map::ground(HALL.at(-13.2, 12.35)) + 0.02;
    outdoors::steps(
        m,
        HALL.at(-17.6, 12.35),
        HALL.at(-13.5, 12.35),
        1.15,
        [SUNK_FLOOR, head],
        Mat::Concrete,
    );
    for i in 0..5 {
        let u = -17.6 + 0.8 * i as f32;
        boxed(
            m,
            Mat::Trim,
            [u, 11.63, u + 0.8, 11.75],
            [
                SUNK_FLOOR,
                SUNK_FLOOR + (head - SUNK_FLOOR) * (i + 1) as f32 / 5.0 + 0.5,
            ],
        );
    }
    // The low seats of the patio.
    for (u, v) in [(-10.6, -16.0), (-3.75, -21.5), (-3.5, -25.5)] {
        boxed(
            m,
            Mat::Concrete,
            [u - 0.22, v - 0.9, u + 0.22, v + 0.9],
            [PATIO_FLOOR, PATIO_FLOOR + 0.45],
        );
    }
    // Tables on the terrace.
    for u in [-12.0, -9.6] {
        let p = HALL.at(u, -11.6);
        m.solid(Mat::Pine, outdoors::round(p, 0.6, 12), TERRACE + 0.7, TERRACE + 0.75);
        m.solid(Mat::Pine, post_plan(p, 0.07), TERRACE, TERRACE + 0.7);
        for k in 0..4 {
            let d = Vec2::from_angle(0.7 + std::f32::consts::FRAC_PI_2 * k as f32);
            furniture::chair(m, p + d * 0.95, -d, TERRACE, Mat::Pine, Mat::Pine);
        }
    }
}

pub fn draw(s: &mut Scene) {
    for (a, b, top) in banks() {
        let f = Face::new(
            Vec3::new(a.x, 0.0, a.y),
            Vec3::new((b - a).y, 0.0, -(b - a).x).normalize(),
        );
        let long = a.distance(b);
        let (from, to) = if (f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0)).dot(Vec3::new(b.x - a.x, 0.0, b.y - a.y)) > 0.0 {
            (0.0, long)
        } else {
            (-long, 0.0)
        };
        slab(s, WHITE, f, [from - 0.02, to + 0.02], [5.5, top - 0.07], [-0.12, 0.12]);
        slab(
            s,
            C(0xd6d1c3),
            f,
            [from - 0.02, to + 0.02],
            [top - 0.07, top],
            [-0.15, 0.15],
        );
    }
    for (i, (p, size)) in shrubs().into_iter().enumerate() {
        shrub(s, p, size, if i < 22 { Mat::DarkLeaf } else { Mat::FreshLeaf });
    }
    flag(s, FLAG, map::ground(FLAG), 10.0, vec2(0.9, 0.3));
    let y = map::ground(FLAG);
    drum(s, RED, [FLAG.x, FLAG.y], (y - 0.1, 0.32), (y + 0.55, 0.24), 4, 0.8);
    outdoors::bench(s, SEAT, Vec2::X, Mat::Pine);
    for (p, look) in BOARDS {
        board(s, p, look);
    }
    // The cooling units in their yard.
    let [u0, v0, u1, v1] = UNITS;
    let g = |u: f32, v: f32| map::ground(HALL.at(u, v));
    HALL.level(
        s,
        C(0x9b9a93),
        &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
        g(u0, v1) + 0.05,
        true,
    );
    let top = g(u0, v1) + 1.25;
    for r in [
        [u0, v0, u0 + 0.12, v1],
        [u0 + 0.12, v1 - 0.12, u1 + 0.1, v1],
        [u0 + 0.12, v0, u1 + 0.1, v0 + 0.12],
    ] {
        HALL.cuboid(s, WHITE, [r[0], r[2]], [7.0, top], [r[1], r[3]]);
    }
    for i in 0..2 {
        for j in 0..5 {
            let (u, v) = (u0 + 1.3 + 1.7 * i as f32, v0 + 1.4 + 1.9 * j as f32);
            let y = g(u0, v1) + 0.05;
            HALL.cuboid(s, C(0xb2b5b0), [u - 0.55, u + 0.55], [y, y + 1.05], [v - 0.6, v + 0.6]);
            for r in [0.42, 0.28, 0.14] {
                let p = HALL.at(u, v);
                drum(
                    s,
                    C(0x3c3f40),
                    [p.x, p.y],
                    (y + 1.04, r),
                    (y + 1.055 + (0.42 - r) * 0.05, r - 0.05),
                    14,
                    0.0,
                );
            }
        }
    }
    // The bricks of the patio, in rows.
    for i in 0..40 {
        let v = -13.8 - 0.4 * i as f32;
        let a = if v > -18.8 { -11.2 } else { -11.2 + (-18.8 - v) * 0.236 };
        let b = if v > -17.4 { -3.35 } else { -3.1 };
        HALL.level(
            s,
            C(0x6b3226),
            &[[a + 0.2, v], [b - 0.2, v], [b - 0.2, v + 0.012], [a + 0.2, v + 0.012]],
            PATIO_FLOOR + 0.008,
            true,
        );
    }
}

/// A board on a slanting stand, with a picture and some lines.
pub fn board(s: &mut Scene, p: Vec2, look: Vec2) {
    let y = map::ground(p);
    let look = look.normalize();
    let f = Face::new(Vec3::new(p.x, y, p.y), Vec3::new(-look.x, 0.0, -look.y));
    for u in [-0.42, 0.42] {
        slab(s, C(0x4a4038), f, [u - 0.04, u + 0.04], [-0.1, 0.82], [-0.05, 0.03]);
    }
    let up = (Vec3::Y * 0.8 + Vec3::new(-look.x, 0.0, -look.y) * -0.6).normalize();
    let out = (Vec3::Y * 0.6 + Vec3::new(-look.x, 0.0, -look.y) * 0.8).normalize();
    let top = Face::new(f.p(0.0, 0.92, 0.0), out);
    let on = |u: f32, v: f32| {
        let q = top.right * u + up * v;
        [q.dot(top.right), q.dot(top.p(0.0, 1.0, 0.0) - top.p(0.0, 0.0, 0.0))]
    };
    let plate = |s: &mut Scene, ink: Ink, [a, b]: [f32; 2], [c, e]: [f32; 2], d: [f32; 2]| {
        prism(s, ink, top, &[on(a, c), on(b, c), on(b, e), on(a, e)], d)
    };
    plate(s, C(0x3f3a35), [-0.55, 0.55], [-0.32, 0.32], [-0.03, 0.0]);
    plate(s, C(0xd9cfae), [-0.51, 0.51], [-0.28, 0.28], [0.0, 0.006]);
    plate(s, C(0x6d8a5a), [-0.45, 0.05], [-0.2, 0.2], [0.006, 0.01]);
    for i in 0..5 {
        plate(
            s,
            C(0x5a5148),
            [0.12, 0.45],
            [0.13 - 0.08 * i as f32, 0.15 - 0.08 * i as f32],
            [0.006, 0.01],
        );
    }
}
