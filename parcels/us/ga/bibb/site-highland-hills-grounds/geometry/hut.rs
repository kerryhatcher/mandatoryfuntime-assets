//! The scout hut: dark boards with battens under a low roof, on a clearing in the woods. No picture of its inside is known, so
//! its door stays shut.
//!
//! Places are given as `l`, metres from the middle towards the front, and `t`, metres to the left of one who looks at the
//! front. Heights are above the lab's floor.

use super::*;

const MIDDLE: Vec2 = Vec2::new(-1652.6, -2442.9);
/// The way that the front looks.
const FRONT: Vec2 = Vec2::new(0.848, 0.530);
const FLOOR: f32 = 15.0;
/// The ground at the front.
const EARTH: f32 = 14.5;

const BOARDS: Ink = C(0x2d2826);
const BATTEN: Ink = C(0x221e1d);
const SHINGLES: Ink = C(0x5c5d62);
const EDGE: Ink = C(0x3a312b);
const DOOR: Ink = C(0x99513d);
const TIMBER: Ink = C(0x75604a);

/// The main part, from its back to its front, and how far it goes to each side.
const MAIN: ([f32; 2], f32) = ([-5.0, 4.8], 3.1);
/// The lower parts at both sides stop short of the front.
const WINGS: ([f32; 2], f32) = ([-5.0, 2.5], 6.1);
const RIDGE: f32 = 19.05;
/// Where the slope changes, and the outer edge: how far out, and how high.
const BREAK: [f32; 2] = [3.45, 17.95];
const EAVE: [f32; 2] = [6.5, 17.55];
const POLE: [f32; 2] = [6.1, 2.75];
/// The brackets of the roof over the door, to the right of its middle.
const BRACKETS: [f32; 4] = [-1.95, -0.65, 1.0, 2.8];

fn at(l: f32, t: f32) -> Vec2 {
    MIDDLE + FRONT * l + FRONT.perp() * t
}

fn plan(l: [f32; 2], t: [f32; 2]) -> Vec<[f32; 2]> {
    [(l[0], t[0]), (l[1], t[0]), (l[1], t[1]), (l[0], t[1])]
        .map(|(l, t)| at(l, t).into())
        .to_vec()
}

fn flat(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

/// A wall seen face on. `v` is the height above the lab's floor.
fn face(l: f32, t: f32, out: Vec2) -> Face {
    let p = at(l, t);
    Face::new(Vec3::new(p.x, 0.0, p.y), flat(out))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // The path that is worn to the door, and the bare earth before the front.
    for piece in ribbon(&[at(5.4, 0.0), at(7.6, -0.4), at(10.5, -1.6), at(14.0, -2.2)], 1.3) {
        s.paint_in(tile, Mat::Dirt, &piece, -4);
    }
    s.paint_in(tile, Mat::Mulch, &plan([2.5, 6.9], [-3.4, 6.4]), -5);
}

pub fn build(m: &mut Model) {
    // The step before the door is a box of timber with a lower one before it.
    let level = |p: Vec2| crate::map::ground(p);
    let low = level(at(5.6, 0.0)) - 0.3;
    for (l, wide, y) in [([4.83, 5.5], 1.5, FLOOR - 0.12), ([5.5, 5.95], 1.7, FLOOR - 0.32)] {
        m.floor(plan(l, [-wide / 2.0, wide / 2.0]), y, y - low, Mat::Pine, Mat::Bark);
    }
}

/// A piece with a front and a back.
fn both(s: &mut Scene, paint: Ink, f: Face, points: &[[f32; 2]], [d0, d1]: [f32; 2]) {
    prism(s, paint, f, points, [d0, d1]);
    let back = Face {
        at: f.at,
        right: -f.right,
        out: -f.out,
    };
    let mirrored: Vec<[f32; 2]> = points.iter().map(|&[u, v]| [-u, v]).collect();
    poly(s, paint, back, &mirrored, -d0);
}

/// Boards with battens on their joints, up to a height that changes along the wall.
fn boards(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], top: impl Fn(f32) -> f32) {
    let mut outline = vec![[u0, FLOOR - 0.12], [u1, FLOOR - 0.12], [u1, top(u1)]];
    if u0 < 0.0 && u1 > 0.0 {
        outline.push([0.0, top(0.0)]);
    }
    outline.push([u0, top(u0)]);
    poly(s, BOARDS, f, &outline, 0.0);
    let count = ((u1 - u0) / 0.3).round() as usize;
    for i in 0..=count {
        let u = (u0 + (u1 - u0) * i as f32 / count as f32).clamp(u0 + 0.015, u1 - 0.015);
        slab(
            s,
            BATTEN,
            f,
            [u - 0.025, u + 0.025],
            [FLOOR - 0.12, top(u) - 0.02],
            [-0.01, 0.022],
        );
    }
}

/// What is under the floor: brick piers with the dark between them.
fn under(s: &mut Scene, f: Face, [u0, u1]: [f32; 2]) {
    panel(s, C(0x14120f), f, [u0, u1], [13.2, FLOOR - 0.1], -0.3);
    slab(s, EDGE, f, [u0, u1], [FLOOR - 0.3, FLOOR - 0.12], [-0.3, 0.01]);
    let count = ((u1 - u0) / 2.2).ceil() as usize;
    for i in 0..=count {
        let u = u0 + 0.22 + (u1 - u0 - 0.44) * i as f32 / count as f32;
        slab(
            s,
            M(Mat::OrangeBrick),
            f,
            [u - 0.2, u + 0.2],
            [13.2, FLOOR - 0.3],
            [-0.29, -0.02],
        );
    }
}

/// The height of the underside of the main roof.
fn under_roof(t: f32) -> f32 {
    RIDGE - 0.13 - (RIDGE - BREAK[1]) * t.abs() / BREAK[0]
}

pub fn draw(s: &mut Scene) {
    let (out, left) = (FRONT, FRONT.perp());
    let front = face(MAIN.0[1], 0.0, out);
    let half = MAIN.1;

    // Walls. `u` on the front runs to the right of one who looks at it.
    boards(s, front, [-half, half], under_roof);
    boards(s, face(MAIN.0[0], 0.0, -out), [-half, half], under_roof);
    for (side, sign) in [(left, 1.0), (-left, -1.0)] {
        // The part of the main room before the wing, the wing's own front and back, and its long side.
        let (short, long) = ((MAIN.0[1] - WINGS.0[1]) / 2.0, (WINGS.0[1] - WINGS.0[0]) / 2.0);
        let near = face(MAIN.0[1] - short, sign * half, side);
        boards(s, near, [-short, short], |_| under_roof(half));
        under(s, near, [-short, short]);
        let far = face(WINGS.0[1] - long, sign * WINGS.1, side);
        boards(s, far, [-long, long], |_| EAVE[1] - 0.08);
        under(s, far, [-long, long]);
        let middle = (half + WINGS.1) / 2.0;
        let wide = (WINGS.1 - half) / 2.0;
        for (l, way) in [(WINGS.0[1], out), (WINGS.0[0], -out)] {
            let f = face(l, sign * middle, way);
            // Which way is outwards along this wall.
            let outer = if f.right.dot(flat(side)) > 0.0 { 1.0 } else { -1.0 };
            boards(s, f, [-wide, wide], |u| {
                17.83 - 0.13 * (u * outer + wide) / (2.0 * wide) * 3.0
            });
            under(s, f, [-wide, wide]);
        }
    }
    under(s, face(MAIN.0[0], 0.0, -out), [-half, half]);
    // Timbers close the front down to the ground.
    for i in 0..4 {
        let v = FLOOR - 0.12 - 0.17 * i as f32;
        slab(
            s,
            if i % 2 == 0 { TIMBER } else { C(0x6a5642) },
            front,
            [-half, half],
            [v - 0.165, v],
            [-0.2, 0.0],
        );
    }

    // Roofs: two slopes on each side.
    for sign in [-1.0, 1.0] {
        let slope = |a: [f32; 2], b: [f32; 2]| {
            [
                [a[0] * sign, a[1]],
                [b[0] * sign, b[1]],
                [b[0] * sign, b[1] - 0.11],
                [a[0] * sign, a[1] - 0.11],
            ]
        };
        both(
            s,
            SHINGLES,
            front,
            &slope([0.0, RIDGE], BREAK),
            [MAIN.0[0] - MAIN.0[1] - 0.4, 0.45],
        );
        both(
            s,
            SHINGLES,
            front,
            &slope(BREAK, EAVE),
            [WINGS.0[0] - MAIN.0[1] - 0.4, WINGS.0[1] - MAIN.0[1] + 0.4],
        );
        // Boards along the edges of the gable.
        bar(
            s,
            EDGE,
            front,
            [0.0, RIDGE - 0.1],
            [BREAK[0] * sign, BREAK[1] - 0.1],
            0.17,
            [0.42, 0.475],
        );
    }

    // The small roof over the door, on brackets.
    let side = Face {
        at: front.at,
        right: -front.out,
        out: front.right,
    };
    both(
        s,
        SHINGLES,
        side,
        &[[0.0, 17.72], [-1.6, 17.33], [-1.6, 17.22], [0.0, 17.58]],
        [-2.15, 3.2],
    );
    slab(s, EDGE, front, [-2.17, 3.22], [17.15, 17.31], [1.6, 1.64]);
    for u in BRACKETS {
        let f = side.moved(0.0, 0.0, u);
        both(
            s,
            BATTEN,
            f,
            &[[0.0, 16.3], [-1.35, 17.18], [-1.35, 17.28], [0.0, 16.42]],
            [-0.04, 0.04],
        );
    }

    // The door has six panels.
    slab(s, EDGE, front, [-0.52, 0.52], [FLOOR - 0.05, FLOOR + 2.12], [0.0, 0.03]);
    slab(s, DOOR, front, [-0.45, 0.45], [FLOOR, FLOOR + 2.05], [0.0, 0.045]);
    for u in [-0.2, 0.2] {
        for v in [[0.2, 0.8], [0.95, 1.5], [1.62, 1.9]] {
            slab(
                s,
                C(0x8a4835),
                front,
                [u - 0.14, u + 0.14],
                [FLOOR + v[0], FLOOR + v[1]],
                [0.04, 0.052],
            );
        }
    }
    slab(
        s,
        M(Mat::Steel),
        front,
        [-0.4, -0.35],
        [FLOOR + 0.95, FLOOR + 1.0],
        [0.045, 0.1],
    );

    sign(s, front.moved(-1.62, FLOOR + 1.42, 0.0));

    // The chimney at the back, and the vent of a stove.
    let stack = at(-5.4, 0.0);
    block(
        s,
        M(Mat::OrangeBrick),
        Vec3::new(stack.x, 16.6, stack.y),
        flat(out),
        Vec3::new(0.78, 6.8, 1.3),
    );
    block(
        s,
        M(Mat::OrangeBrick),
        Vec3::new(stack.x, 19.9, stack.y),
        flat(out),
        Vec3::new(0.88, 0.14, 1.4),
    );
    let vent = at(1.6, -1.9);
    lathe(
        s,
        M(Mat::Steel),
        vent.into(),
        &[(18.2, 0.09), (19.0, 0.09), (19.0, 0.16), (19.1, 0.16), (19.16, 0.02)],
        10,
        0.0,
    );

    // The flagpole with its rope.
    let pole = at(POLE[0], POLE[1]);
    let foot = up(pole, 0.0).y;
    lathe(
        s,
        M(Mat::Trim),
        pole.into(),
        &[(foot - 0.2, 0.045), (foot + 6.4, 0.03)],
        10,
        0.0,
    );
    lathe(
        s,
        M(Mat::Gold),
        pole.into(),
        &[(foot + 6.38, 0.02), (foot + 6.45, 0.06), (foot + 6.51, 0.02)],
        8,
        0.0,
    );
    let rope = pole + left * 0.09;
    block(
        s,
        M(Mat::Trim),
        Vec3::new(rope.x, foot + 3.7, rope.y),
        Vec3::X,
        Vec3::new(0.012, 5.2, 0.012),
    );

    // The table of loose boards, on white legs.
    let table = Face::new(up(at(6.1, 4.4), 0.0), flat(out));
    for (d, turn) in [(-0.22, 0.0), (0.0, 0.03), (0.22, -0.02)] {
        let f = Face {
            at: table.p(turn * 4.0, 0.0, d),
            ..table
        };
        slab(s, C(0x8f8371), f, [-1.28, 1.28], [0.46, 0.5], [-0.1, 0.1]);
    }
    for u in [-1.1, 1.1] {
        for d in [-0.24, 0.24] {
            slab(
                s,
                M(Mat::Trim),
                table,
                [u - 0.045, u + 0.045],
                [-0.2, 0.46],
                [d - 0.045, d + 0.045],
            );
        }
    }

    // A timber lies along the edge of the clearing, right of the front.
    for (a, b) in outdoors::pieces(&[at(5.0, -3.8), at(6.2, -10.0)], 1.6) {
        let (from, to) = (up(a, 0.04), up(b, 0.04));
        let along = (to - from).normalize();
        ink(s, TIMBER, |batch| {
            batch.tilted_block(
                (from + to) / 2.0,
                along,
                (Vec3::Y - along * along.y).normalize(),
                Vec3::new(from.distance(to), 0.16, 0.14),
            )
        });
    }
    debug_assert!((up(at(6.0, 0.0), 0.0).y - EARTH).abs() < 0.5);
}

/// The troop's sign has the shape of Georgia. The middle of it is at the origin of `f`.
fn sign(s: &mut Scene, f: Face) {
    const SHAPE: [[f32; 2]; 23] = [
        [265.0, 235.0],
        [500.0, 235.0],
        [490.0, 300.0],
        [510.0, 380.0],
        [600.0, 490.0],
        [650.0, 600.0],
        [685.0, 670.0],
        [665.0, 770.0],
        [640.0, 830.0],
        [635.0, 920.0],
        [605.0, 935.0],
        [575.0, 920.0],
        [565.0, 990.0],
        [535.0, 1012.0],
        [515.0, 990.0],
        [512.0, 955.0],
        [250.0, 955.0],
        [190.0, 935.0],
        [190.0, 800.0],
        [215.0, 680.0],
        [200.0, 580.0],
        [210.0, 450.0],
        [195.0, 350.0],
    ];
    // From the photo's dots to metres.
    let put = |[x, y]: [f32; 2]| [(x - 437.0) * 0.00178, (620.0 - y) * 0.00155];
    prism(s, C(0xb8bd92), f, &SHAPE.map(put), [0.0, 0.06]);
    for (words, x, y) in [
        ("BSA", 335.0, 295.0),
        ("TROOP", 355.0, 408.0),
        ("170", 512.0, 520.0),
        ("MACON", 335.0, 835.0),
        ("GA", 578.0, 835.0),
    ] {
        let [u, v] = put([x, y]);
        s.letters(Mat::Charcoal, words, f.p(u, v, 0.064), f.right, f.out, 0.0155);
    }
    // The badge of the scouts: a lily with three leaves, tied at the foot.
    let yellow = C(0xd3c14e);
    let mut leaf = |points: &[[f32; 2]]| {
        prism(
            s,
            yellow,
            f,
            &points.iter().map(|&p| put(p)).collect::<Vec<_>>(),
            [0.06, 0.068],
        )
    };
    leaf(&[
        [330.0, 495.0],
        [358.0, 560.0],
        [348.0, 680.0],
        [312.0, 680.0],
        [302.0, 560.0],
    ]);
    leaf(&[
        [240.0, 560.0],
        [275.0, 550.0],
        [298.0, 600.0],
        [306.0, 675.0],
        [280.0, 660.0],
    ]);
    leaf(&[
        [420.0, 560.0],
        [385.0, 550.0],
        [362.0, 600.0],
        [354.0, 675.0],
        [380.0, 660.0],
    ]);
    leaf(&[[262.0, 690.0], [398.0, 690.0], [375.0, 745.0], [285.0, 745.0]]);
}
