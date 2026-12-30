//! The round porch in front with its Ionic columns, the steps, and the small porch between the back arms.

use super::*;

/// The front of the round porch, and the middle and radius of its curve.
pub const NOSE: f32 = -7.35;
const RADIUS: f32 = 7.65;
const HUB: f32 = NOSE + RADIUS;
/// How far to each side the curve goes before it meets the arms.
const REACH: f32 = 0.757;
pub const REAR_EDGE: f32 = 8.9;
pub const BRIDGE: [f32; 4] = [-0.9, REAR_EDGE, 0.9, 12.4];
const CAPS: f32 = 44.1;
const COLUMNS: [f32; 4] = [-3.45, -1.2, 1.2, 3.45];

/// The curve at a distance from its middle, from left to right.
fn curve(r: f32, from: f32, to: f32, parts: usize) -> Vec<[f32; 2]> {
    (0..=parts)
        .map(|i| from + (to - from) * i as f32 / parts as f32)
        .map(|a| [r * a.sin(), HUB - r * a.cos()])
        .collect()
}

pub fn front() -> Vec<[f32; 2]> {
    let corners: Vec<_> = curve(RADIUS, -REACH, REACH, 20)
        .into_iter()
        .chain([DOOR, [-DOOR[0], DOOR[1]]])
        .collect();
    FRAME.outline(&corners)
}

pub fn back() -> Vec<[f32; 2]> {
    let wide = BACK[0] + REAR_EDGE - BACK[1];
    FRAME.outline(&[[-BACK[0], BACK[1]], BACK, [wide, REAR_EDGE], [-wide, REAR_EDGE]])
}

/// The rails between the columns, as angles from the middle of the curve. The steps come up in the middle.
fn rails() -> [[f32; 2]; 4] {
    let r = RADIUS - 0.35;
    let [_, _, a, b] = COLUMNS.map(|u| (u / r).asin());
    [
        [-REACH + 0.02, -b - 0.03],
        [-b + 0.03, -a - 0.03],
        [a + 0.03, b - 0.03],
        [b + 0.03, REACH - 0.02],
    ]
}

fn on_curve(u: f32) -> Vec2 {
    let r = RADIUS - 0.35;
    at(u, HUB - (r * r - u * u).sqrt())
}

/// A smooth column with a round base and a scroll at each side of its head.
fn column(s: &mut Scene, p: Vec2, out: Vec3) {
    let c = [p.x, p.y];
    lathe(
        s,
        WHITE,
        c,
        &[
            (FLOOR, 0.26),
            (FLOOR + 0.08, 0.26),
            (FLOOR + 0.1, 0.24),
            (FLOOR + 0.16, 0.25),
            (FLOOR + 0.21, 0.21),
        ],
        16,
        0.0,
    );
    lathe(
        s,
        WHITE,
        c,
        &[(FLOOR + 0.21, 0.195), (FLOOR + 1.1, 0.19), (CAPS - 0.26, 0.155)],
        16,
        0.0,
    );
    lathe(
        s,
        SHADE,
        c,
        &[(CAPS - 0.26, 0.17), (CAPS - 0.22, 0.17), (CAPS - 0.12, 0.21)],
        16,
        0.0,
    );
    let f = Face::new(Vec3::new(p.x, 0.0, p.y), out);
    slab(s, WHITE, f, [-0.24, 0.24], [CAPS - 0.06, CAPS], [-0.22, 0.22]);
    slab(s, WHITE, f, [-0.22, 0.22], [CAPS - 0.15, CAPS - 0.06], [-0.17, 0.17]);
    for back in [false, true] {
        let f = if back {
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            }
        } else {
            f
        };
        for way in [-1.0, 1.0] {
            let rim = circle(way * 0.225, CAPS - 0.165, 0.085, 0.0, std::f32::consts::TAU, 12);
            prism(s, WHITE, f, &rim[..12], [0.0, 0.18]);
            ring(s, SHADE, f, [way * 0.225, CAPS - 0.165], 0.03, 0.05, [0.18, 0.187]);
        }
    }
}

/// Turned balusters between two rails, along a curve or a straight line.
fn balusters(s: &mut Scene, line: &[[f32; 2]], y: f32) {
    for w in line.windows(2) {
        let (f, half) = between(w[0], w[1]);
        slab(s, WHITE, f, [-half, half], [y + 0.06, y + 0.14], [-0.05, 0.05]);
        slab(s, WHITE, f, [-half, half], [y + 0.72, y + 0.82], [-0.07, 0.07]);
        let count = ((half * 2.0 / 0.19).round() as usize).max(1);
        for i in 0..count {
            let p = f.p(-half + (i as f32 + 0.5) * half * 2.0 / count as f32, 0.0, 0.0);
            lathe(
                s,
                WHITE,
                [p.x, p.z],
                &[
                    (y + 0.14, 0.04),
                    (y + 0.2, 0.04),
                    (y + 0.32, 0.055),
                    (y + 0.5, 0.028),
                    (y + 0.6, 0.042),
                    (y + 0.72, 0.042),
                ],
                6,
                0.0,
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    for u in COLUMNS {
        let p = on_curve(u);
        column(s, p, Vec3::new(p.x, 0.0, p.y) - p3(0.0, 0.0, HUB));
    }
    let beam = curve(RADIUS - 0.35, -REACH, REACH, 20);
    run(s, WHITE, &beam, [-0.2, 0.16], [CAPS, CAPS + 0.35]);
    run(s, WHITE, &beam, [-0.2, 0.12], [CAPS + 0.35, LOW - 0.25]);
    run(s, WHITE, &beam, [-0.2, 0.3], [LOW - 0.18, LOW - 0.07]);
    run(s, SHADE, &beam, [-0.2, 0.4], [LOW - 0.07, LOW]);
    for w in beam.windows(2) {
        let (f, half) = between(w[0], w[1]);
        for i in 0..5 {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / 5.0;
            slab(s, WHITE, f, [u - 0.03, u + 0.03], [LOW - 0.25, LOW - 0.18], [0.0, 0.2]);
        }
    }
    // The roof, the ceiling, and the foot of the porch.
    let sheet = |s: &mut Scene, paint: Ink, r: f32, y: f32, way: f32| {
        let corners: Vec<_> = curve(r, -REACH, REACH, 20)
            .into_iter()
            .chain([DOOR, [-DOOR[0], DOOR[1]]])
            .map(|[u, v]| p3(u, y, v))
            .collect();
        sheet3(s, paint, &corners, corners[0] + Vec3::Y * way * 900.0);
    };
    sheet(s, C(0xdad8d2), RADIUS + 0.04, LOW + 0.005, 1.0);
    sheet(s, C(0xbccac6), RADIUS - 0.4, CAPS + 0.3, -1.0);
    let edge = curve(RADIUS, -REACH, REACH, 20);
    let gap = 10 - 3;
    for line in [&edge[..=gap], &edge[20 - gap..]] {
        run(s, SHADE, line, [0.0, 0.06], [FLOOR - 0.32, FLOOR - 0.1]);
    }
    for [a, b] in rails() {
        balusters(s, &curve(RADIUS - 0.35, a, b, 4), FLOOR);
    }
    let top = curve(RADIUS - 0.3, -REACH, REACH, 20);
    balusters(s, &top, LOW);
    for i in [0, 4, 8, 12, 16, 20] {
        let [u, v] = top[i];
        cuboid(s, WHITE, [u - 0.1, u + 0.1], [LOW, LOW + 0.88], [v - 0.1, v + 0.1]);
    }
    cheeks(s);
    // A lantern hangs before the door.
    let p = at(0.0, -3.6);
    drum(s, C(0x25282a), [p.x, p.y], (43.75, 0.01), (44.4, 0.01), 4, 0.0);
    drum(s, M(Mat::LitGlass), [p.x, p.y], (43.38, 0.08), (43.66, 0.13), 6, 0.0);
    drum(s, C(0x25282a), [p.x, p.y], (43.66, 0.15), (43.77, 0.03), 6, 0.0);
    rear(s);
}

/// The sloping walls beside the steps, each with an urn at its foot.
fn cheeks(s: &mut Scene) {
    let foot = map::ground(at(0.0, -11.6));
    for way in [-1.0, 1.0] {
        let f = right(way * 1.1);
        let (a, b) = (NOSE + 0.02, NOSE - 4.25);
        let shape = [
            [b, FOOT],
            [a, FOOT],
            [a, FLOOR + 0.25],
            [a - 0.5, FLOOR + 0.25],
            [b + 0.6, foot + 0.6],
            [b, foot + 0.6],
        ];
        prism(s, WHITE, f, &shape, [-0.15, 0.15]);
        prism(
            s,
            WHITE,
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            },
            &shape.map(|[u, v]| [-u, v]),
            [-0.15, 0.15],
        );
        let p = at(way * 1.1, b + 0.28);
        let y = foot + 0.6;
        lathe(
            s,
            SHADE,
            [p.x, p.y],
            &[
                (y, 0.14),
                (y + 0.05, 0.14),
                (y + 0.08, 0.06),
                (y + 0.16, 0.06),
                (y + 0.26, 0.15),
                (y + 0.42, 0.2),
                (y + 0.45, 0.17),
            ],
            12,
            0.0,
        );
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, y + 0.5, p.y), Vec3::new(0.16, 0.12, 0.16));
    }
}

fn rear(s: &mut Scene) {
    let [half, wall] = BACK;
    for u in [-2.9, -1.25, 1.25, 2.9] {
        let v = REAR_EDGE - 0.25;
        cuboid(s, WHITE, [u - 0.1, u + 0.1], [FLOOR, CAPS], [v - 0.1, v + 0.1]);
        cuboid(
            s,
            SHADE,
            [u - 0.14, u + 0.14],
            [CAPS - 0.14, CAPS],
            [v - 0.14, v + 0.14],
        );
    }
    let reach = |v: f32| half + v - wall;
    let v = REAR_EDGE - 0.25;
    let beam = [[reach(v), v], [-reach(v), v]];
    run(s, WHITE, &beam, [-0.15, 0.15], [CAPS, 44.85]);
    run(s, SHADE, &beam, [-0.15, 0.36], [44.85, 45.0]);
    let edge = REAR_EDGE + 0.12;
    let corners = [
        p3(-half, 45.4, wall),
        p3(half, 45.4, wall),
        p3(reach(edge), LOW + 0.005, edge),
        p3(-reach(edge), LOW + 0.005, edge),
    ];
    sheet3(s, C(0xdad8d2), &corners, corners[0] + Vec3::Y * 900.0);
    let ceiling = [
        p3(-half, CAPS + 0.2, wall),
        p3(half, CAPS + 0.2, wall),
        p3(reach(v), CAPS + 0.2, v),
        p3(-reach(v), CAPS + 0.2, v),
    ];
    sheet3(s, C(0xbccac6), &ceiling, ceiling[0] - Vec3::Y * 900.0);
    for u in [BRIDGE[0] + 0.05, BRIDGE[2] - 0.05] {
        balusters(s, &[[u, REAR_EDGE - 0.2], [u, BRIDGE[3] - 0.05]], FLOOR);
        for v in [REAR_EDGE + 0.1, BRIDGE[3] - 0.1] {
            cuboid(
                s,
                WHITE,
                [u - 0.08, u + 0.08],
                [FOOT, FLOOR + 0.9],
                [v - 0.08, v + 0.08],
            );
        }
    }
    for u in [[-1.35, -2.8], [-3.0, -reach(v)], [2.8, 1.35], [reach(v), 3.0]] {
        let (a, b) = (u[0].max(u[1]), u[0].min(u[1]));
        balusters(s, &[[a, v], [b, v]], FLOOR);
    }
}
