//! The blockhouse: a basement of rubble, a storey of concrete logs on it, a wider storey over that, and a watchtower on the roof.

use super::*;

/// The basement, the first floor and the second.
pub const FLOORS: [f32; 3] = [38.2, 40.95, 45.1];
/// Half the width of the lower part and of the upper one, round the middle.
const LOWER: f32 = 4.45;
const UPPER: f32 = 5.4;
const MID: f32 = 4.45;
const STONE_TOP: f32 = 40.85;
const JETTY: f32 = 44.85;
const PLATE: f32 = 49.2;
const THICK: f32 = 0.3;
/// The eaves, and the rise of the roof for each metre.
const EAVES: [f32; 2] = [5.86, 49.28];
const SLOPE: f32 = 0.84;
/// Half the width of the well of the stairs, and the post in its middle.
pub const WELL: f32 = 1.5;
const POST: f32 = 0.27;
/// The windows of both storeys: half the width, foot and top.
const WINDOWS: [[f32; 3]; 2] = [[0.42, 42.05, 42.9], [0.42, 46.7, 47.5]];

const LOWER_LOGS: [Ink; 3] = [C(0xa98d64), C(0xb5986e), C(0x9f845e)];
const UPPER_LOGS: [Ink; 3] = [C(0x9c9680), C(0xa39d87), C(0x958f7a)];
const INNER_LOGS: [Ink; 3] = [C(0x7b5f45), C(0x866a4e), C(0x71573f)];
const PALE_LOGS: [Ink; 3] = [C(0x8f8a7c), C(0x999486), C(0x858072)];
const JOINT: Ink = C(0x5d5242);
const SHAKES: [Ink; 3] = [C(0x6b5d50), C(0x75675a), C(0x615448)];
const RUBBLE: Kind = Kind::Stone([C(0x9a6038), C(0x7d6450), C(0x8d7a62), C(0xa56f42)]);

pub fn runs() -> Vec<Run> {
    let outer = Side {
        wall: C(0x8a6a4e),
        trim: WOOD,
        kind: RUBBLE,
        floor: None,
    };
    let inner = Side {
        wall: C(0x8a7862),
        trim: WOOD,
        kind: RUBBLE,
        floor: Some(FLOORS[0]),
    };
    sides(&BLOCK, [-LOWER, 0.0, LOWER, 2.0 * MID])
        .into_iter()
        .enumerate()
        .map(|(k, [a, b])| {
            let door = Leaf {
                id: "fort_hawkins_block",
                label: "Blockhouse door",
                mat: Mat::Bark,
                panes: 0,
                back: true,
                left: true,
                open: false,
            };
            let holes = if k == 0 {
                vec![Hole {
                    at: [LOWER - 0.62, LOWER + 0.62],
                    y: [FLOORS[0], 40.3],
                    fill: Fill::Door(door),
                }]
            } else {
                vec![]
            };
            Run {
                a,
                b,
                sides: [outer, inner],
                thick: [THICK, THICK],
                foot: 37.2,
                high: STONE_TOP,
                crown: vec![],
                lights: vec![],
                base: None,
                holes,
            }
        })
        .collect()
}

/// A place in the well: the angle in quarter turns, and how far out. The landing is the quarter round 0, toward the door.
fn round(quarter: f32, far: f32) -> Vec2 {
    let (sin, cos) = (quarter * std::f32::consts::FRAC_PI_2).sin_cos();
    BLOCK.at(sin * far, MID - cos * far)
}
/// How far the edge of the square well is in that direction.
fn edge(quarter: f32) -> f32 {
    let (sin, cos) = (quarter * std::f32::consts::FRAC_PI_2).sin_cos();
    WELL / sin.abs().max(cos.abs())
}

/// The treads of both flights: the angles in quarters, from and to, the height, and the floor below.
fn treads() -> Vec<([f32; 2], f32, f32)> {
    let flight = |k: usize, count: usize| {
        (0..count).map(move |i| {
            let at = |i: usize| 0.5 + 3.0 * i as f32 / count as f32;
            (
                [at(i), at(i + 1)],
                FLOORS[k] + (FLOORS[k + 1] - FLOORS[k]) * (i + 1) as f32 / (count + 1) as f32,
                FLOORS[k],
            )
        })
    };
    flight(0, 13).chain(flight(1, 20)).collect()
}
fn wedge([a, b]: [f32; 2], near: f32) -> Vec<[f32; 2]> {
    let mut plan = vec![round(a, near), round(a, edge(a))];
    // The corner of the well, when it is between them.
    let corner = (a - 0.5).ceil() + 0.5;
    if corner > a + 0.001 && corner < b - 0.001 {
        plan.push(round(corner, edge(corner)));
    }
    plan.extend([round(b, edge(b)), round(b, near)]);
    wound(plan.into_iter().map(Vec2::into).collect())
}

pub fn build(m: &mut Model) {
    let (stone, floor) = (Mat::Cobble, Mat::Stucco);
    let far = LOWER - 2.0 * THICK;
    m.floor(
        BLOCK.plan([-far - 0.02, 0.012, far + 0.02, MID * 2.0 - 0.58]),
        FLOORS[0],
        0.3,
        stone,
        stone,
    );
    for (k, half) in [(1, LOWER - 0.02), (2, UPPER - 0.02)] {
        let y = FLOORS[k];
        for r in [
            [-half, MID - half, half, MID - WELL],
            [-half, MID + WELL, half, MID + half],
            [-half, MID - WELL, -WELL, MID + WELL],
            [WELL, MID - WELL, half, MID + WELL],
        ] {
            m.floor(BLOCK.plan(r), y, 0.235, floor, floor);
        }
        m.floor(
            wound(
                [round(-0.5, 0.0), round(-0.5, edge(0.5)), round(0.5, edge(0.5))]
                    .map(Into::into)
                    .to_vec(),
            ),
            y,
            0.2,
            floor,
            floor,
        );
    }
    for (at, y, _) in treads() {
        m.floor(wedge(at, POST * 0.6), y, 0.06, Mat::Bark, Mat::Bark);
    }
    for (y, lumens) in [(40.4, 22_000.0), (44.2, 30_000.0), (48.6, 42_000.0)] {
        for way in [-1.0, 1.0] {
            m.light(BLOCK.at(2.7 * way, MID + 2.4 * way), y, lumens, 9.0);
        }
    }
}

/// The easels on the second floor: place, and the way that they look.
const EASELS: [(f32, f32, Vec2); 3] = [
    (4.5, 8.5, vec2(-0.7, -0.7)),
    (-4.4, 8.5, vec2(0.7, -0.7)),
    (4.5, 0.3, vec2(-0.7, 0.7)),
];
/// The benches on the two upper floors: floor, place, whether along `u`, and length.
const BENCHES: [(usize, [f32; 2], bool, f32); 8] = [
    (1, [-2.6, 0.75], true, 1.4),
    (1, [3.7, 5.6], false, 1.3),
    (1, [-3.7, 4.2], false, 1.3),
    (2, [-2.2, 4.4], false, 1.2),
    (2, [2.2, 3.6], false, 1.2),
    (2, [0.4, 6.7], true, 1.2),
    (2, [-4.6, 1.6], false, 1.8),
    (2, [2.4, 9.2], true, 1.8),
];

/// A face of the storey `k` on each side, and the one within.
fn faces(half: f32) -> [Face; 4] {
    [
        BLOCK.facing(MID - half),
        BLOCK.right(half).moved(MID, 0.0, 0.0),
        BLOCK.behind(MID + half),
        BLOCK.left(-half).moved(-MID, 0.0, 0.0),
    ]
}

/// A wall with one window in its middle, seen from outside or within.
fn pierced(s: &mut Scene, f: Face, half: f32, [low, high]: [f32; 2], [w, foot, top]: [f32; 3], ink: Ink) {
    for (u, y) in [
        ([-half, half], [low, foot]),
        ([-half, half], [top, high]),
        ([-half, -w], [foot, top]),
        ([w, half], [foot, top]),
    ] {
        panel(s, ink, f, u, y, 0.0);
    }
}

pub fn draw(s: &mut Scene) {
    for (k, half, low, high, skins) in [
        (0, LOWER, STONE_TOP, JETTY, [LOWER_LOGS, INNER_LOGS]),
        (1, UPPER, JETTY - 0.02, PLATE, [UPPER_LOGS, PALE_LOGS]),
    ] {
        let window = WINDOWS[k];
        let floor = FLOORS[k + 1];
        for (i, f) in faces(half).into_iter().enumerate() {
            let within = Face::new(f.p(0.0, 0.0, -THICK), -f.out);
            let hole = [-window[0], window[0], window[1], window[2]];
            pierced(s, f, half, [low, high], window, JOINT);
            pierced(s, within, half - THICK, [floor, high], window, JOINT);
            logs(
                s,
                f,
                [-half + 0.001, half - 0.001],
                [low, high],
                (0.4, 0.372, 0.03),
                &skins[0],
                &[hole],
            );
            logs(
                s,
                within,
                [-half + THICK, half - THICK],
                [floor, high],
                (0.4, 0.372, 0.03),
                &skins[1],
                &[hole],
            );
            // The boards at the corners of the upper storey, and the ends of the logs at those of the lower one.
            for way in [-1.0f32, 1.0] {
                let u = [way * half, way * (half - 0.2)];
                let u = [u[0].min(u[1]), u[0].max(u[1])];
                if k == 1 {
                    slab(
                        s,
                        UPPER_LOGS[0],
                        f,
                        [u[0] - 0.04, u[1] + 0.04],
                        [low, high],
                        [0.03, 0.05],
                    );
                } else {
                    for j in 0..5 {
                        let y = low + 0.4 + 0.8 * j as f32;
                        slab(
                            s,
                            LOWER_LOGS[j % 3],
                            f,
                            u,
                            [y.min(high - 0.36), (y + 0.34).min(high)],
                            [0.03, 0.045],
                        );
                    }
                }
            }
            // The four sides of the opening.
            let [w, foot, top] = window;
            for (a, b, toward) in [
                ([-w, foot], [-w, top], [0.0, foot]),
                ([w, foot], [w, top], [0.0, foot]),
                ([-w, foot], [w, foot], [0.0, top]),
                ([-w, top], [w, top], [0.0, foot]),
            ] {
                sheet3(
                    s,
                    WOOD,
                    &[
                        f.p(a[0], a[1], 0.03),
                        f.p(b[0], b[1], 0.03),
                        f.p(b[0], b[1], -THICK - 0.03),
                        f.p(a[0], a[1], -THICK - 0.03),
                    ],
                    f.p(toward[0], toward[1], -0.1),
                );
            }
            // A shutter that hangs open, flat on the wall or half way.
            let hinge = f.p(w, (foot + top) / 2.0, 0.05);
            let turn = if (i + k) % 2 == 0 { 0.12f32 } else { 0.75 };
            let way = f.right * turn.cos() + f.out * turn.sin();
            block(s, WOOD, hinge + way * w, way, Vec3::new(2.0 * w, top - foot, 0.04));
            // The holes for muskets.
            let y = (foot + top) / 2.0 + 0.24;
            for j in 0..10 {
                let u = -half + 0.55 + (2.0 * half - 1.1) * j as f32 / 9.0;
                if u.abs() > w + 0.12 {
                    slab(
                        s,
                        BLACK,
                        f,
                        [u - 0.035, u + 0.035],
                        [y - 0.035, y + 0.035],
                        [0.03, 0.034],
                    );
                    slab(
                        s,
                        WHITE,
                        within,
                        [u - 0.04, u + 0.04],
                        [y - 0.04, y + 0.04],
                        [0.03, 0.034],
                    );
                }
            }
        }
    }
    // The boards of the floors, the beams under the first and the second floor, and those that hold the wider storey.
    for (k, half) in [(1, LOWER - THICK), (2, UPPER - THICK)] {
        let y = FLOORS[k];
        for i in 1..12 {
            let v = MID - half + 2.0 * half * i as f32 / 12.0;
            let parts: &[[f32; 2]] = if (v - MID).abs() < WELL {
                &[[-1.0, 0.0], [0.0, 1.0]]
            } else {
                &[[-1.0, 1.0]]
            };
            for p in parts {
                let ends = p.map(|t| if t == 0.0 { 0.0 } else { t * half });
                let ends = match (ends, parts.len()) {
                    ([a, _], 2) if a < 0.0 => [a, -WELL - 0.02],
                    ([_, b], 2) => [WELL + 0.02, b],
                    (e, _) => e,
                };
                BLOCK.level(
                    s,
                    C(0x857f74),
                    &[
                        [ends[0], v - 0.008],
                        [ends[1], v - 0.008],
                        [ends[1], v + 0.008],
                        [ends[0], v + 0.008],
                    ],
                    y + 0.012,
                    true,
                );
            }
        }
        let under = y - 0.22;
        for u in [-3.0, -WELL - 0.1, WELL + 0.1, 3.0] {
            BLOCK.cuboid(
                s,
                C(0x8d8778),
                [u - 0.09, u + 0.09],
                [under - 0.26, under + 0.02],
                [0.5, 2.0 * MID - 0.5],
            );
        }
    }
    for i in 0..5 {
        let t = -4.0 + 2.0 * i as f32;
        for (u, v) in [
            ([t - 0.1, t + 0.1], [MID - UPPER, 0.0]),
            ([t - 0.1, t + 0.1], [2.0 * MID, MID + UPPER]),
        ] {
            BLOCK.cuboid(s, C(0x8a7f68), u, [JETTY - 0.24, JETTY - 0.02], v);
        }
        for u in [[-UPPER, -LOWER], [LOWER, UPPER]] {
            BLOCK.cuboid(
                s,
                C(0x8a7f68),
                u,
                [JETTY - 0.24, JETTY - 0.02],
                [MID + t - 0.1, MID + t + 0.1],
            );
        }
    }
    roof(s);
    stairs(s);
    exhibits(s);
    // The lintel over the door, its iron straps, and the bronze plate beside it.
    let f = BLOCK.facing(0.0);
    slab(s, C(0xaaa391), f, [-1.0, 1.0], [40.36, 40.84], [0.0, 0.05]);
    slab(s, C(0x4b5a48), f, [-1.5, -1.0], [39.3, 39.62], [0.02, 0.05]);
}

fn roof(s: &mut Scene) {
    let ring = |r: f32, y: f32| [[-r, y, MID - r], [r, y, MID - r], [r, y, MID + r], [-r, y, MID + r]];
    let at = |r: f32| EAVES[1] + (EAVES[0] - r) * SLOPE;
    const COURSES: usize = 24;
    let top = 0.86;
    for i in 0..COURSES {
        let r = |i: usize| EAVES[0] + (top - EAVES[0]) * i as f32 / COURSES as f32;
        let (a, b) = (ring(r(i), at(r(i)) + 0.025), ring(r(i + 1), at(r(i + 1)) + 0.004));
        for k in 0..4 {
            let j = (k + 1) % 4;
            let corners = [a[k], a[j], b[j], b[k]].map(|[u, y, v]| BLOCK.p3(u, y, v));
            sheet3(s, SHAKES[(i * 5 + k) % 3], &corners, corners[0] + Vec3::Y * 1e4);
            if i == 0 {
                continue;
            }
            let edge = [a[k], a[j]].map(|[u, y, v]| BLOCK.p3(u, y, v));
            sheet3(
                s,
                C(0x43392f),
                &[edge[0] - Vec3::Y * 0.025, edge[1] - Vec3::Y * 0.025, edge[1], edge[0]],
                BLOCK.p3([0.0, 1e4, 0.0, -1e4][k], 50.0, [-1e4, 0.0, 1e4, 0.0][k]),
            );
        }
    }
    let low = |r: f32| at(r) - 0.06;
    let (a, b) = (ring(EAVES[0], low(EAVES[0])), ring(top, low(top)));
    for k in 0..4 {
        let j = (k + 1) % 4;
        let corners = [a[k], a[j], b[j], b[k]].map(|[u, y, v]| BLOCK.p3(u, y, v));
        sheet3(s, C(0xa9824f), &corners, corners[0] - Vec3::Y * 1e4);
        let board = [a[k], a[j]].map(|[u, y, v]| BLOCK.p3(u, y, v));
        sheet3(
            s,
            WOOD,
            &[board[0], board[1], board[1] + Vec3::Y * 0.09, board[0] + Vec3::Y * 0.09],
            BLOCK.p3([0.0, 1e4, 0.0, -1e4][k], 50.0, [-1e4, 0.0, 1e4, 0.0][k]),
        );
        // The rafters, and the larger one at each corner.
        let along = |t: f32, r: f32, y: f32| {
            let c = r * t;
            match k {
                0 => [c, y, MID - r],
                1 => [r, y, MID + c],
                2 => [-c, y, MID + r],
                _ => [-r, y, MID - c],
            }
        };
        for i in 1..14 {
            let u = -EAVES[0] + 2.0 * EAVES[0] * i as f32 / 14.0;
            let reach = u.abs().max(top);
            stick(
                s,
                &BLOCK,
                WOOD,
                along(u / UPPER, UPPER, low(UPPER) - 0.07),
                along(u / reach, reach, low(reach) - 0.07),
                [0.06, 0.14],
            );
        }
        stick(
            s,
            &BLOCK,
            WOOD,
            along(1.0, UPPER - 0.1, low(UPPER) - 0.12),
            along(1.0, top, low(top) - 0.12),
            [0.14, 0.2],
        );
    }
    // The ladder and the plank that hang under the watchtower.
    for u in [-0.25, 0.25] {
        stick(s, &BLOCK, WOOD, [u, 50.6, 5.4], [u, 53.2, 4.9], [0.07, 0.09]);
    }
    for i in 0..8 {
        let t = i as f32 / 8.0;
        stick(
            s,
            &BLOCK,
            WOOD,
            [-0.25, 50.75 + 2.4 * t, 5.37 - 0.46 * t],
            [0.25, 50.75 + 2.4 * t, 5.37 - 0.46 * t],
            [0.04, 0.04],
        );
    }
    BLOCK.cuboid(s, WOOD, [-1.3, 1.3], [50.5, 50.58], [5.1, 5.7]);
    for u in [-1.2, 1.2] {
        stick(s, &BLOCK, WOOD, [u, 50.55, 5.4], [u * 0.8, low(1.2), 5.4], [0.06, 0.06]);
    }
    // The watchtower.
    let foot = at(top) - 0.1;
    for f in faces(top - 0.02) {
        for i in 0..8 {
            slab(
                s,
                if i % 2 == 0 { C(0x4c3b31) } else { C(0x554338) },
                f,
                [-top + 0.02, top - 0.02],
                [foot + 0.145 * i as f32, foot + 0.145 * (i + 1) as f32 - 0.012],
                [-0.05, 0.0],
            );
        }
        slab(s, WOOD, f, [-top, top], [foot + 1.33, foot + 1.39], [-0.05, 0.0]);
        slab(s, WOOD, f, [-top, top], [foot + 2.1, foot + 2.22], [-0.08, 0.02]);
    }
    for u in [-top + 0.09, top - 0.09] {
        for v in [MID - top + 0.09, MID + top - 0.09] {
            BLOCK.cuboid(
                s,
                C(0xb5b0a4),
                [u - 0.07, u + 0.07],
                [foot + 1.1, foot + 2.15],
                [v - 0.07, v + 0.07],
            );
        }
    }
    let t = 1.12;
    BLOCK.hip(
        s,
        SHAKES[1],
        [-t, MID - t, t, MID + t],
        [-0.02, MID - 0.02, 0.02, MID + 0.02],
        [foot + 2.15, foot + 2.95],
    );
    let c = BLOCK.p3(0.0, 0.0, MID);
    drum(s, IRON, [c.x, c.z], (foot + 2.9, 0.035), (foot + 6.2, 0.02), 6, 0.0);
}

fn stairs(s: &mut Scene) {
    let c = BLOCK.p3(0.0, 0.0, MID);
    let top = FLOORS[2] + 1.05;
    lathe(
        s,
        C(0x9d9682),
        [c.x, c.z],
        &[
            (FLOORS[0], POST),
            (top - 0.2, POST),
            (top - 0.02, POST * 0.75),
            (top + 0.08, 0.02),
        ],
        14,
        0.0,
    );
    // The posts at the corners of the well, the rails round it on each floor, and the strings and rails of the flights.
    for q in [0.5, 1.5, 2.5, 3.5] {
        let p = round(q, edge(q));
        let square = |s: &mut Scene, low: f32, high: f32, half: f32| {
            let f = Face::new(up2(p, 0.0), BLOCK.turned(Vec2::X));
            slab(s, WOOD, f, [-half, half], [low, high], [-half, half]);
        };
        square(s, FLOORS[0], FLOORS[2], 0.07);
        square(s, FLOORS[1], FLOORS[1] + 1.15, 0.09);
        square(s, FLOORS[2], FLOORS[2] + 1.15, 0.09);
    }
    let mut rail = |a: Vec2, b: Vec2, y: f32| {
        beam(s, WOOD, up2(a, y + 1.0), up2(b, y + 1.0), [0.07, 0.09]);
        beam(s, WOOD, up2(a, y + 0.22), up2(b, y + 0.92), [0.05, 0.09]);
        beam(s, WOOD, up2(a, y + 0.92), up2(b, y + 0.22), [0.04, 0.09]);
    };
    for y in [FLOORS[1], FLOORS[2]] {
        for q in [1.0, 2.0, 3.0] {
            rail(round(q - 0.5, edge(0.5)), round(q + 0.5, edge(0.5)), y);
        }
    }
    rail(round(0.5, POST), round(0.5, edge(0.5)), FLOORS[2]);
    let parts = treads();
    for w in parts.windows(2) {
        let ((a, y0, k0), (b, y1, k1)) = (w[0], w[1]);
        if k0 != k1 {
            continue;
        }
        let inside = |q: f32| round(q, edge(q) - 0.05);
        let mut stops = vec![a[0]];
        let corner = (a[0] - 0.5).ceil() + 0.5;
        if corner > a[0] + 0.001 && corner < b[0] - 0.001 {
            stops.push(corner);
        }
        stops.push(b[0]);
        let y = |q: f32| y0 + (y1 - y0) * (q - a[0]) / (b[0] - a[0]);
        for p in stops.windows(2) {
            let [m, n] = [p[0], p[1]].map(|q| up2(inside(q), y(q)));
            beam(s, C(0x5a3c28), m - Vec3::Y * 0.12, n - Vec3::Y * 0.12, [0.05, 0.26]);
            beam(s, WOOD, m + Vec3::Y * 0.9, n + Vec3::Y * 0.9, [0.05, 0.08]);
        }
    }
}

fn exhibits(s: &mut Scene) {
    for (floor, [u, v], along, long) in BENCHES {
        let way = if along { BLOCK.at(1.0, 0.0) } else { BLOCK.at(0.0, 1.0) } - BLOCK.at(0.0, 0.0);
        log_bench(s, BLOCK.at(u, v), way, FLOORS[floor], long);
    }
    // Three small models of the fort that scouts made.
    let y = FLOORS[0] + 0.76;
    for (u, v, k) in [(1.8, 7.85, 0.75), (3.1, 7.9, 1.2), (3.4, 6.2, 0.9)] {
        BLOCK.cuboid(
            s,
            C(0x7a4a36),
            [u - 0.3 * k, u + 0.3 * k],
            [y, y + 0.03],
            [v - 0.25, v + 0.25],
        );
        for (half, low, high, ink) in [
            (0.13, 0.03, 0.16, C(0x8f8272)),
            (0.13, 0.16, 0.34, C(0x5a4033)),
            (0.16, 0.34, 0.54, C(0x634738)),
        ] {
            BLOCK.cuboid(
                s,
                ink,
                [u - half * k, u + half * k],
                [y + low * k, y + high * k],
                [v - half * k, v + half * k],
            );
        }
        let t = 0.19 * k;
        BLOCK.hip(
            s,
            C(0x7d5535),
            [u - t, v - t, u + t, v + t],
            [u - 0.03, v - 0.03, u + 0.03, v + 0.03],
            [y + 0.54 * k, y + 0.68 * k],
        );
        BLOCK.cuboid(
            s,
            C(0x5a4033),
            [u - 0.03 * k, u + 0.03 * k],
            [y + 0.66 * k, y + 0.78 * k],
            [v - 0.03 * k, v + 0.03 * k],
        );
    }
    // The stripes of the blankets.
    let f = BLOCK.facing(7.55);
    for i in 0..11 {
        let u = 1.36 + 0.215 * i as f32;
        slab(
            s,
            if i % 3 == 0 { BLACK } else { C(0x5d6f78) },
            f,
            [u, u + 0.09],
            [FLOORS[0] + 0.1, FLOORS[0] + 0.755],
            [0.0, 0.01],
        );
    }
    let f = Face::new(BLOCK.p3(3.0, 0.0, 6.3), BLOCK.turned(-Vec2::X));
    for i in 0..4 {
        slab(
            s,
            [BLACK, WHITE][i % 2],
            f,
            [-0.88, 0.88],
            [FLOORS[0] + 0.18 + 0.15 * i as f32, FLOORS[0] + 0.23 + 0.15 * i as f32],
            [0.0, 0.01],
        );
    }
    // Carved stones, a log to sit on, and maps on the walls.
    let y = FLOORS[0];
    BLOCK.cuboid(s, C(0xbdb39b), [-3.75, -2.95], [y, y + 0.55], [7.5, 8.15]);
    let f = BLOCK.facing(7.5);
    for i in 0..7 {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / 7.0;
        bar(
            s,
            C(0x9d937c),
            f,
            [-3.35, y + 0.1],
            [-3.35 + 0.28 * a.cos(), y + 0.1 + 0.34 * a.sin()],
            0.06,
            [0.0, 0.03],
        );
    }
    let way = BLOCK.at(0.0, 1.0) - BLOCK.at(0.0, 0.0);
    log_bench(s, BLOCK.at(-3.6, 5.95), way, y, 1.4);
    for (f, u, wide, ink) in [
        (BLOCK.right(-3.85), 3.0, 0.7, C(0xd8cfae)),
        (BLOCK.facing(8.3), 0.4, 0.8, C(0xd5c9a4)),
        (BLOCK.facing(8.3), -1.6, 0.5, C(0x7a3a36)),
    ] {
        slab(
            s,
            PLANK,
            f,
            [u - wide / 2.0 - 0.05, u + wide / 2.0 + 0.05],
            [y + 1.1, y + 1.85],
            [0.0, 0.045],
        );
        slab(
            s,
            ink,
            f,
            [u - wide / 2.0, u + wide / 2.0],
            [y + 1.15, y + 1.8],
            [0.045, 0.05],
        );
    }
    // On the first floor: a spinning wheel with baskets and gourds on a green rug, and a lamp on the table.
    let y = FLOORS[1];
    BLOCK.level(
        s,
        C(0x2f6a58),
        &[[2.2, 1.3], [4.1, 1.3], [4.1, 2.6], [2.2, 2.6]],
        y + 0.016,
        true,
    );
    let f = Face::new(BLOCK.p3(3.2, y, 1.75), BLOCK.turned(Vec2::Y));
    ring(s, WOOD, f, [0.0, 0.95], 0.5, 0.54, [-0.03, 0.03]);
    for i in 0..6 {
        let a = std::f32::consts::PI * i as f32 / 6.0;
        bar(
            s,
            WOOD,
            f,
            [-0.5 * a.cos(), 0.95 - 0.5 * a.sin()],
            [0.5 * a.cos(), 0.95 + 0.5 * a.sin()],
            0.02,
            [-0.01, 0.01],
        );
    }
    bar(s, PLANK, f, [-0.6, 0.35], [0.7, 0.5], 0.09, [-0.09, 0.09]);
    for (a, b) in [
        ([-0.45, 0.0], [-0.4, 0.37]),
        ([0.5, 0.0], [0.45, 0.45]),
        ([0.0, 0.42], [0.0, 0.95]),
    ] {
        bar(s, WOOD, f, a, b, 0.05, [-0.05, 0.05]);
    }
    for (u, v, r, ink) in [
        (2.75, 2.25, 0.17, C(0x9a6236)),
        (3.75, 2.3, 0.12, C(0xa85a34)),
        (4.0, 2.05, 0.09, C(0x6a4a34)),
    ] {
        let c = BLOCK.p3(u, 0.0, v);
        lathe(
            s,
            ink,
            [c.x, c.z],
            &[
                (y + 0.02, r * 0.8),
                (y + r, r),
                (y + r * 1.9, r * 0.75),
                (y + r * 1.95, 0.02),
            ],
            10,
            0.0,
        );
    }
    let c = BLOCK.p3(-3.2, 0.0, 7.7);
    lathe(
        s,
        C(0xcfd6d2),
        [c.x, c.z],
        &[
            (y + 0.76, 0.06),
            (y + 0.8, 0.05),
            (y + 0.84, 0.08),
            (y + 0.94, 0.05),
            (y + 1.1, 0.04),
        ],
        10,
        0.0,
    );
    // On the second: the map in relief on its table, pictures on easels, and logs along the walls.
    let y = FLOORS[2];
    BLOCK.cuboid(s, WHITE, [-1.0, 0.6], [y + 0.78, y + 0.9], [8.9, 9.5]);
    BLOCK.level(
        s,
        C(0x3f6a45),
        &[[-0.95, 8.95], [0.55, 8.95], [0.55, 9.45], [-0.95, 9.45]],
        y + 0.912,
        true,
    );
    for u in [-0.9, 0.5] {
        BLOCK.cuboid(s, IRON, [u - 0.02, u + 0.02], [y, y + 0.78], [9.15, 9.19]);
    }
    let f = BLOCK.facing(9.5);
    slab(s, C(0x1f7a4a), f, [-0.85, 0.45], [y + 0.92, y + 2.15], [-0.03, 0.0]);
    for (a, b) in [
        ([-0.7, 1.1], [-0.3, 1.7]),
        ([-0.3, 1.7], [0.1, 1.5]),
        ([0.1, 1.5], [0.3, 2.0]),
        ([-0.6, 2.0], [-0.3, 1.7]),
    ] {
        bar(
            s,
            C(0x8fc7a4),
            f,
            [a[0], y + a[1]],
            [b[0], y + b[1]],
            0.025,
            [0.0, 0.006],
        );
    }
    for (u, v, out) in EASELS {
        let f = Face::new(BLOCK.p3(u, y, v), BLOCK.turned(out));
        for w in [-0.3, 0.3] {
            bar(s, WOOD, f, [w, 0.0], [w * 0.3, 1.5], 0.04, [-0.03, 0.0]);
        }
        slab(s, BLACK, f, [-0.36, 0.36], [0.72, 1.3], [0.0, 0.03]);
        slab(s, C(0xc8772e), f, [-0.31, 0.31], [0.77, 1.25], [0.03, 0.036]);
        slab(s, C(0x5b3420), f, [-0.12, 0.1], [0.86, 1.1], [0.036, 0.04]);
    }
}
