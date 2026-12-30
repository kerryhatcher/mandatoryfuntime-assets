// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
const BRICK: Ink = M(Mat::RedBrick);
const FOOT: f32 = 26.8;
/// The roof, the roof of the dock and of the canopy, and the floor by the yard.
const ROOF: f32 = 36.7;
const LOW_ROOF: f32 = 34.3;
const FLOOR: f32 = 30.65;
const CANOPY: [f32; 4] = [11.05, 12.0, 12.6, 36.7];
/// The middles of the windows in the south and in the west, and of the lift doors to the yard; the width of each.
const SOUTH: [f32; 3] = [2.12, 5.4, 8.66];
const WEST: [f32; 8] = [34.8, 29.5, 25.3, 21.1, 17.0, 12.9, 8.7, 4.5];
const WINDOW: [f32; 2] = [2.26, 1.62];
const SILL: f32 = 31.81;
const LIFTS: [f32; 5] = [34.87, 29.7, 25.5, 21.3, 17.1];
const LIFT: [f32; 2] = [2.9, 3.15];
/// The yellow posts beside the lift doors.
const POSTS: [f32; 6] = [36.6, 33.2, 31.4, 28.0, 27.2, 23.8];
const POSTS_AT: f32 = 11.75;
const METER: [f32; 4] = [6.0, 37.62, 6.95, 37.95];

pub fn draw_blocks(s: &mut Scene) {
    for (rect, top) in [
        ([-0.2, 0.0, 12.4, 12.0], ROOF),
        ([-0.2, 12.0, 11.0, 37.6], ROOF),
        ([12.4, 3.4, 17.9, 11.9], LOW_ROOF),
    ] {
        let plan = wound(FRAME.rect(rect));
        s.mat(Mat::RedBrick).walls(&plan, FOOT, top);
        s.mat(Mat::Roof).sheet(&plan, top, true);
        s.tops.push((plan, top));
    }
}
/// The sheds and the lean-to: the plan of each, its eaves and its ridge, and whether the ridge runs along `u`.
const SHEDS: [([f32; 4], f32, f32, bool); 2] = [
    ([2.6, -12.2, 9.6, -8.3], 33.3, 33.95, true),
    ([2.0, -7.6, 9.6, -3.5], 33.25, 33.65, false),
];
const LEAN_TO: [f32; 4] = [-0.2, -3.3, 10.0, -0.05];

fn at(u: f32, v: f32, y: f32) -> Vec3 {
    let p = FRAME.at(u, v);
    Vec3::new(p.x, y, p.y)
}

fn way(d: Vec2) -> Vec3 {
    Vec3::new(d.x, 0.0, d.y)
}

/// A window of two by four panes with a white frame, on a sill of stone.
fn window(s: &mut Scene, f: Face) {
    let [wide, high] = WINDOW;
    let half = wide / 2.0;
    slab(s, M(Mat::Trim), f, [-half, half], [0.0, high], [0.0, 0.03]);
    slab(
        s,
        C(0xcfcdc6),
        f,
        [-half - 0.1, half + 0.1],
        [-0.12, 0.0],
        [0.0, 0.08],
    );
    for i in 0..4 {
        let y = [
            i as f32 * high / 4.0 + 0.04,
            (i + 1) as f32 * high / 4.0 - 0.03,
        ];
        for u in [[-half + 0.06, -0.05], [0.05, half - 0.06]] {
            panel(s, M(Mat::Glass), f, u, y, 0.036);
        }
    }
}

/// A lift door of four by seven panels, two rows of them of glass.
fn lift(s: &mut Scene, f: Face) {
    let [wide, high] = LIFT;
    let half = wide / 2.0;
    slab(s, C(0x9b9d9c), f, [-half, half], [-0.4, high], [0.0, 0.03]);
    for row in 0..7 {
        let y = [
            row as f32 * high / 7.0 + 0.025,
            (row + 1) as f32 * high / 7.0 - 0.015,
        ];
        for i in 0..4 {
            let u = [
                -half + i as f32 * wide / 4.0 + 0.025,
                -half + (i + 1) as f32 * wide / 4.0 - 0.025,
            ];
            panel(
                s,
                if row == 2 || row == 3 {
                    M(Mat::Glass)
                } else {
                    C(0xc4c6c4)
                },
                f,
                u,
                y,
                0.036,
            );
        }
    }
    for u in [-half - 0.05, half + 0.05] {
        slab(
            s,
            M(Mat::Trim),
            f,
            [u - 0.05, u + 0.05],
            [-0.4, high],
            [0.0, 0.06],
        );
    }
}

/// A door of slats that rolls up.
fn shutter(s: &mut Scene, f: Face, wide: f32, high: f32) {
    slab(
        s,
        C(0x5d6064),
        f,
        [-wide / 2.0 - 0.12, wide / 2.0 + 0.12],
        [-0.4, high + 0.14],
        [0.0, 0.04],
    );
    let count = (high / 0.4) as usize;
    for i in 0..count {
        let y = i as f32 * high / count as f32;
        slab(
            s,
            C(0xc9c8c0),
            f,
            [-wide / 2.0, wide / 2.0],
            [y, y + high / count as f32 - 0.03],
            [0.04, 0.08],
        );
    }
    panel(s, M(Mat::Glass), f, [-0.9, 0.9], [1.5, 1.85], 0.09);
}

pub fn draw(s: &mut Scene) {
    let (east, south) = (way(FRAME.u), way(FRAME.v));
    for u in SOUTH {
        window(s, Face::new(at(u, 37.6, SILL), south));
    }
    for v in WEST {
        window(s, Face::new(at(-0.2, v, SILL), -east));
    }
    for v in [31.8, 13.9] {
        boxed(
            s,
            M(Mat::Trim),
            [-0.38, v - 0.09, -0.2, v + 0.09],
            [FOOT, ROOF - 0.9],
        );
    }
    // The white edge of the roof.
    for plan in [
        [-0.26, 37.54, 11.06, 37.66],
        [10.94, 12.0, 11.06, 37.54],
        [-0.26, -0.06, -0.14, 37.54],
    ] {
        boxed(s, M(Mat::Trim), plan, [ROOF - 0.22, ROOF + 0.08]);
    }
    // Doors to the yard, under the canopy and in the dock.
    for v in LIFTS {
        lift(s, Face::new(at(11.0, v, FLOOR), east));
    }
    for v in POSTS {
        let p = FRAME.at(POSTS_AT, v);
        lathe(
            s,
            M(Mat::Yellow),
            [p.x, p.y],
            &[
                (FLOOR - 0.3, 0.14),
                (FLOOR + 0.78, 0.14),
                (FLOOR + 0.87, 0.1),
                (FLOOR + 0.9, 0.0),
            ],
            12,
            0.0,
        );
        boxed(
            s,
            M(Mat::Yellow),
            [POSTS_AT - 0.04, v - 0.04, POSTS_AT + 0.04, v + 0.04],
            [FLOOR + 0.85, FLOOR + 1.85],
        );
    }
    let sign = Face::new(at(11.0, 24.0, 35.65), east);
    s.letters(
        Mat::WhitePaint,
        "U.S. POST OFFICE",
        sign.p(0.0, 0.0, 0.05),
        sign.right,
        sign.out,
        0.042,
    );
    // The gas meter with its pipes, at the south wall.
    let grey = C(0x6f7476);
    for (plan, y) in [
        ([6.5, 37.7, 6.8, 37.92], [30.35, 30.75]),
        ([6.0, 37.74, 6.08, 37.82], [29.7, 30.55]),
        ([6.0, 37.74, 6.6, 37.82], [30.5, 30.58]),
        ([6.62, 37.74, 6.7, 37.82], [30.75, 31.0]),
        ([6.4, 37.72, 6.95, 37.8], [30.95, 31.03]),
    ] {
        boxed(s, grey, plan, y);
    }
    shutter(s, Face::new(at(17.9, 6.0, FLOOR), east), 3.2, 3.0);
    let f = Face::new(at(17.9, 10.2, FLOOR), east);
    slab(s, M(Mat::Trim), f, [-0.58, 0.58], [-0.3, 2.2], [0.0, 0.04]);
    slab(s, C(0x5d6064), f, [-0.5, 0.5], [0.02, 2.12], [0.04, 0.08]);
    boxed(s, M(Mat::Trim), CANOPY, [LOW_ROOF - 0.23, LOW_ROOF + 0.18]);
    boxed(
        s,
        M(Mat::Roof),
        [CANOPY[0], CANOPY[1] + 0.1, CANOPY[2] - 0.1, CANOPY[3] - 0.1],
        [LOW_ROOF + 0.16, LOW_ROOF + 0.21],
    );

    // Vents, hatches and lamps on the roof.
    for [u, v] in [
        [4.8, 5.6],
        [1.0, 10.1],
        [5.0, 16.3],
        [5.1, 26.7],
        [5.0, 35.5],
    ] {
        let p = FRAME.at(u, v);
        lathe(
            s,
            M(Mat::Steel),
            [p.x, p.y],
            &[
                (ROOF - 0.1, 0.3),
                (ROOF + 0.4, 0.3),
                (ROOF + 0.42, 0.55),
                (ROOF + 0.65, 0.45),
                (ROOF + 0.8, 0.02),
            ],
            12,
            0.0,
        );
    }
    for [u, v] in [
        [0.9, 2.7],
        [10.0, 3.3],
        [0.9, 15.0],
        [0.9, 32.6],
        [0.9, 36.3],
        [9.9, 33.1],
        [9.9, 36.5],
    ] {
        boxed(
            s,
            M(Mat::Trim),
            [u - 0.55, v - 0.55, u + 0.55, v + 0.55],
            [ROOF - 0.1, ROOF + 0.3],
        );
        boxed(
            s,
            M(Mat::Metal),
            [u - 0.18, v - 0.18, u + 0.18, v + 0.18],
            [ROOF + 0.28, ROOF + 0.38],
        );
    }
    for v in [14.0, 23.0, 29.5] {
        // A pole lamp on the west edge, over the lane below.
        boxed(
            s,
            M(Mat::Metal),
            [0.1, v - 0.05, 0.2, v + 0.05],
            [ROOF, ROOF + 1.6],
        );
        boxed(
            s,
            M(Mat::Metal),
            [-1.1, v - 0.04, 0.2, v + 0.04],
            [ROOF + 1.55, ROOF + 1.63],
        );
        boxed(
            s,
            M(Mat::SignGlow),
            [-1.5, v - 0.16, -1.05, v + 0.16],
            [ROOF + 1.48, ROOF + 1.6],
        );
    }

    for (i, (plan, eave, ridge, along_u)) in SHEDS.into_iter().enumerate() {
        let [u0, v0, u1, v1] = plan;
        let wall = if i == 0 { C(0xc6c4bb) } else { C(0xaeb1b0) };
        boxed(s, wall, plan, [29.6, eave]);
        let roof = if i == 0 { C(0xd9d6cd) } else { C(0x9ea4a6) };
        let (um, vm) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
        let (o, high) = (0.2, eave + 0.02);
        let above = at(um, vm, 80.0);
        if along_u {
            for v in [v0 - o, v1 + o] {
                sheet3(
                    s,
                    roof,
                    &[
                        at(u0 - o, v, high),
                        at(u1 + o, v, high),
                        at(u1 + o, vm, ridge),
                        at(u0 - o, vm, ridge),
                    ],
                    above,
                );
            }
            for (u, out) in [(u0, -east), (u1, east)] {
                sheet3(
                    s,
                    wall,
                    &[at(u, v0, eave), at(u, v1, eave), at(u, vm, ridge)],
                    at(u, vm, eave) + out * 50.0,
                );
            }
        } else {
            for u in [u0 - o, u1 + o] {
                sheet3(
                    s,
                    roof,
                    &[
                        at(u, v0 - o, high),
                        at(u, v1 + 0.1, high),
                        at(um, v1 + 0.1, ridge),
                        at(um, v0 - o, ridge),
                    ],
                    above,
                );
            }
            for (v, out) in [(v0, -south), (v1, south)] {
                sheet3(
                    s,
                    wall,
                    &[at(u0, v, eave), at(u1, v, eave), at(um, v, ridge)],
                    at(um, v, eave) + out * 50.0,
                );
            }
        }
        shutter(s, Face::new(at(u1, vm, FLOOR), east), 2.4, 2.4);
    }
    boxed(s, C(0x9a8278), LEAN_TO, [29.6, 33.2]);
    boxed(
        s,
        C(0x8e7d78),
        [
            LEAN_TO[0] - 0.1,
            LEAN_TO[1] - 0.1,
            LEAN_TO[2] + 0.15,
            LEAN_TO[3],
        ],
        [33.2, 33.4],
    );
    slab(
        s,
        C(0x5d6064),
        Face::new(at(LEAN_TO[2], -1.7, FLOOR), east),
        [-0.5, 0.5],
        [-0.2, 2.1],
        [0.0, 0.05],
    );
}
