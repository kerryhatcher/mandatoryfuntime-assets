//! The visitor center of logs: a porch along its front, a museum room, a room for the film, and what is behind them. It stands in a
//! yard that is cut into the hill, behind a wall of concrete.

use super::*;

pub const FLOOR: f32 = 34.55;
/// The yard round it.
pub const YARD: f32 = 33.8;
const CEILING: f32 = 37.4;
/// The eaves, the ridge and where it is, and the rise for each metre.
const EAVES: f32 = 38.1;
const RIDGE: [f32; 2] = [5.75, 41.43];
const SLOPE: f32 = 0.58;
const WALLS: [f32; 4] = [-9.9, 2.5, 9.9, 11.1];
const POSTS: [f32; 7] = [-9.95, -6.8, -3.7, -0.6, 2.4, 6.2, 9.95];
/// The middle of the front door, and of the windows in the front.
const DOOR: f32 = 0.9;
const WINDOWS: [f32; 2] = [-5.3, 5.6];
/// The wall that holds the hill, from left to right.
const BANK: [[f32; 2]; 5] = [
    [-16.2, 11.2],
    [-14.6, 13.4],
    [-11.5, 14.2],
    [12.35, 14.2],
    [12.35, -2.2],
];
/// The deck at the right end: where the steps up to the path begin and end.
const DECK: [f32; 2] = [12.5, 13.9];

const LOG: [Ink; 4] = [C(0xa67a4b), C(0xb0854f), C(0x9a7046), C(0xab8152)];
const INNER: [Ink; 4] = [C(0xc2894a), C(0xcb9450), C(0xba8145), C(0xc68e4c)];
const CHINK: Ink = C(0xd9d3c3);

pub fn cut() -> Vec<[f32; 2]> {
    wound(CABIN.outline(&[
        [-13.5, -0.6],
        [12.25, -0.6],
        [12.25, 14.1],
        [-11.5, 14.1],
        [-13.5, 13.6],
    ]))
}
/// The height of the ground at the edge of the cut, over the part of it that is behind the middle of the house.
pub fn rim(p: Vec2) -> Option<f32> {
    let d = p - CABIN.at(0.0, 0.0);
    let [u, v] = [CABIN.at(1.0, 0.0), CABIN.at(0.0, 1.0)].map(|q| d.dot(q - CABIN.at(0.0, 0.0)));
    (v > 6.6 && v < 15.0 && u > -13.0 && u < 13.2).then(|| {
        let t = ((u + 13.0) / 7.0).clamp(0.0, 1.0);
        let e = ((u - 5.0) / 8.0).clamp(0.0, 1.0);
        36.0 + 1.7 * t - 1.0 * e - 1.2 * e * ((14.0 - v) / 8.0).clamp(0.0, 1.0)
    })
}

fn front_door(id: &'static str) -> Leaf {
    Leaf {
        id,
        label: "Visitor center door",
        mat: Mat::Pine,
        panes: 0,
        back: true,
        left: true,
        open: false,
    }
}

pub fn runs() -> Vec<Run> {
    let outer = Side {
        wall: CHINK,
        trim: PINE,
        kind: Kind::Plain,
        floor: None,
    };
    let inner = Side {
        floor: Some(FLOOR),
        ..outer
    };
    let boards = Side {
        wall: C(0xcf9b58),
        trim: PINE,
        kind: Kind::Boards,
        floor: Some(FLOOR),
    };
    let window = |u: f32| Hole {
        at: [u - 0.5, u + 0.5],
        y: [FLOOR + 0.75, FLOOR + 2.2],
        fill: Fill::Glass(1),
    };
    let mut all: Vec<_> = sides(&CABIN, WALLS)
        .into_iter()
        .enumerate()
        .map(|(k, [a, b])| {
            let holes = match k {
                0 => vec![
                    Hole {
                        at: [DOOR - 0.92 - WALLS[0], DOOR + 0.92 - WALLS[0]],
                        y: [FLOOR, FLOOR + 2.15],
                        fill: Fill::Pair(front_door("fort_hawkins_cabin_left"), "fort_hawkins_cabin_right"),
                    },
                    window(WINDOWS[0] - WALLS[0]),
                    window(WINDOWS[1] - WALLS[0]),
                ],
                1 => vec![window(3.4)],
                2 => vec![window(14.9), window(18.0)],
                _ => vec![window(6.0)],
            };
            let end = vec![
                [0.0, 39.45],
                [RIDGE[0] - WALLS[1], RIDGE[1] - 0.12],
                [WALLS[3] - WALLS[1], 38.2],
            ];
            let crown = match k {
                1 => end,
                3 => end.iter().rev().map(|&[u, y]| [WALLS[3] - WALLS[1] - u, y]).collect(),
                _ => vec![],
            };
            let high = [39.45, 38.2, 38.2, 38.2][k];
            Run {
                a,
                b,
                sides: [outer, inner],
                thick: [0.12, 0.1],
                foot: 33.5,
                high,
                crown,
                lights: vec![],
                base: None,
                holes,
            }
        })
        .collect();
    let door = |u: f32, id: &'static str, label: &'static str, back: bool| Hole {
        at: [u - 0.55, u + 0.55],
        y: [FLOOR, FLOOR + 2.1],
        fill: Fill::Door(Leaf {
            id,
            label,
            mat: Mat::Pine,
            panes: 0,
            back,
            left: true,
            open: false,
        }),
    };
    let mut part = |a: [f32; 2], b: [f32; 2], holes: Vec<Hole>| {
        let [a, b] = [a, b].map(|[u, v]| CABIN.at(u, v));
        all.push(Run {
            a,
            b,
            sides: [boards, boards],
            thick: [0.06, 0.06],
            foot: FLOOR,
            high: CEILING,
            crown: vec![],
            lights: vec![],
            base: None,
            holes,
        });
    };
    part(
        [-3.44, 2.73],
        [-3.44, 10.87],
        vec![
            door(2.0, "fort_hawkins_film", "Film room door", true),
            door(6.6, "fort_hawkins_office", "Office door", true),
        ],
    );
    part(
        [-9.67, 7.3],
        [-3.57, 7.3],
        vec![door(1.6, "fort_hawkins_toilet", "Toilet door", true)],
    );
    part([-6.4, 7.43], [-6.4, 10.87], vec![]);
    all
}

pub fn build(m: &mut Model) {
    let deck = Mat::OakFloor;
    m.floor(cut(), YARD, 0.3, Mat::Lawn, Mat::Dirt);
    m.floor(
        CABIN.plan([WALLS[0] + 0.05, WALLS[1], WALLS[2] - 0.05, WALLS[3] - 0.05]),
        FLOOR,
        0.25,
        deck,
        Mat::Bark,
    );
    m.floor(
        CABIN.plan([-10.1, 0.25, 10.1, WALLS[1]]),
        FLOOR,
        0.2,
        Mat::Pine,
        Mat::Bark,
    );
    // The ramp along the left end, and the deck to the path at the right one.
    m.floor(CABIN.plan([-11.9, 0.25, -10.1, 2.2]), FLOOR, 0.2, Mat::Pine, Mat::Bark);
    m.ramp(
        CABIN.at(-11.15, 11.0),
        CABIN.at(-11.15, 2.2),
        1.5,
        YARD,
        FLOOR,
        0.12,
        Mat::Pine,
        Mat::Bark,
    );
    m.floor(
        CABIN.plan([10.1, 0.25, DECK[0], 1.95]),
        FLOOR,
        0.2,
        Mat::Pine,
        Mat::Bark,
    );
    let high = map::ground(CABIN.at(DECK[1] + 0.4, 1.1)) + 0.04;
    outdoors::steps(
        m,
        CABIN.at(DECK[0], 1.1),
        CABIN.at(DECK[1], 1.1),
        1.6,
        [FLOOR, high],
        Mat::Pine,
    );
    outdoors::steps(
        m,
        CABIN.at(DOOR, -1.7),
        CABIN.at(DOOR, 0.25),
        2.5,
        [33.66, FLOOR],
        Mat::Concrete,
    );
    for (u, v, lumens) in [
        (0.2, 5.0, 60_000.0),
        (6.4, 5.0, 60_000.0),
        (0.2, 9.0, 50_000.0),
        (6.4, 9.0, 50_000.0),
        (-6.5, 5.0, 40_000.0),
        (-5.0, 9.2, 25_000.0),
        (-8.0, 9.2, 25_000.0),
    ] {
        m.light(CABIN.at(u, v), CEILING - 0.15, lumens, 9.0);
    }
    for u in [-5.2, 0.9, 7.0] {
        m.light(CABIN.at(u, 1.4), 37.6, 16_000.0, 8.0);
    }
}

/// The rails of the porch, the deck and the ramp, each with its feet.
fn rails() -> Vec<[[f32; 3]; 2]> {
    let y = FLOOR;
    vec![
        [[-11.85, y, 0.32], [-0.6, y, 0.32]],
        [[2.4, y, 0.32], [DECK[0], y, 0.32]],
        [[DECK[0], y, 0.32], [DECK[1], y + 0.7, 0.32]],
        [[10.05, y, 1.93], [DECK[0], y, 1.93]],
        [[DECK[0], y, 1.93], [DECK[1], y + 0.7, 1.93]],
        [[-11.88, y, 0.32], [-11.88, y, 2.2]],
        [[-11.88, y, 2.2], [-11.88, YARD, 11.0]],
        [[-10.42, y, 2.5], [-10.42, YARD, 11.0]],
        [[-0.42, 33.66, -1.7], [-0.42, y, 0.32]],
        [[2.22, 33.66, -1.7], [2.22, y, 0.32]],
    ]
}

/// The top of the wall that holds the hill.
fn top(p: Vec2) -> f32 {
    let out = (p - CABIN.at(-1.0, 5.0)).normalize();
    (map::ground(p + out * 0.8) + 0.12).max(33.95)
}

pub fn draw(s: &mut Scene) {
    let holes = |k: usize| -> Vec<[f32; 4]> {
        RUNS[4 + k]
            .holes
            .iter()
            .map(|h| {
                [
                    h.at[0] - 0.13,
                    h.at[1] + 0.13,
                    h.y[0] - if h.y[0] > FLOOR + 0.1 { 0.1 } else { 0.0 },
                    h.y[1] + 0.13,
                ]
            })
            .collect()
    };
    let long = |k: usize| {
        if k.is_multiple_of(2) {
            WALLS[2] - WALLS[0]
        } else {
            WALLS[3] - WALLS[1]
        }
    };
    for k in 0..4 {
        let run = &RUNS[4 + k];
        let (f, within) = (run.front(), run.back());
        let cuts = holes(k);
        let back: Vec<_> = cuts
            .iter()
            .map(|h| [long(k) - h[1], long(k) - h[0], h[2], h[3]])
            .collect();
        let high = [39.35, 38.1, 38.1, 38.1][k];
        logs(
            s,
            f,
            [-0.1, long(k) + 0.1],
            [FLOOR - 0.45, high],
            (0.33, 0.24, 0.05),
            &LOG,
            &cuts,
        );
        logs(
            s,
            within,
            [0.23, long(k) - 0.23],
            [FLOOR, CEILING],
            (0.33, 0.25, 0.04),
            &INNER,
            &back,
        );
        // The ends of the logs at the corners.
        if k % 2 == 1 {
            // Those of the gable get shorter toward the ridge.
            let mut y = high + 0.02;
            while y < RIDGE[1] - 0.45 {
                let a = ((y + 0.3 - EAVES) / SLOPE).max(WALLS[1]) - WALLS[1];
                let b = (2.0 * RIDGE[0] - (y + 0.3 - EAVES) / SLOPE).min(WALLS[3]) - WALLS[1];
                let (a, b) = if k == 1 { (a, b) } else { (long(k) - b, long(k) - a) };
                if b > a + 0.1 {
                    slab(s, LOG[(y * 3.0) as usize % 4], f, [a, b], [y, y + 0.24], [0.0, 0.05]);
                }
                y += 0.33;
            }
        }
    }
    roof(s);
    porch(s);

    bank(s);
}

fn roof(s: &mut Scene) {
    let (a, b) = (-10.45, 10.45);
    const COURSES: usize = 30;
    for (from, to) in [(0.0, RIDGE[0]), (2.0 * RIDGE[0], RIDGE[0])] {
        let at = |t: f32| (from + (to - from) * t, EAVES + (RIDGE[1] - EAVES) * t);
        for i in 0..COURSES {
            let ((v0, y0), (v1, y1)) = (at(i as f32 / COURSES as f32), at((i + 1) as f32 / COURSES as f32));
            let corners = [
                CABIN.p3(a, y0 + 0.016, v0),
                CABIN.p3(b, y0 + 0.016, v0),
                CABIN.p3(b, y1, v1),
                CABIN.p3(a, y1, v1),
            ];
            sheet3(
                s,
                [C(0x66655f), C(0x706f68), C(0x5e5d58)][i * 7 % 3],
                &corners,
                corners[0] + Vec3::Y * 1e4,
            );
        }
        let ((v0, y0), (v1, y1)) = (at(0.0), at(1.0));
        let under = [
            CABIN.p3(a, y0 - 0.07, v0),
            CABIN.p3(b, y0 - 0.07, v0),
            CABIN.p3(b, y1 - 0.07, v1),
            CABIN.p3(a, y1 - 0.07, v1),
        ];
        sheet3(s, C(0xb98d58), &under, under[0] - Vec3::Y * 1e4);
        for u in [a, b] {
            stick(
                s,
                &CABIN,
                C(0x7a5836),
                [u, y0 - 0.06, v0],
                [u, y1 - 0.06, v1],
                [0.05, 0.18],
            );
        }
        stick(
            s,
            &CABIN,
            C(0x5f6163),
            [a, y0 - 0.05, v0],
            [b, y0 - 0.05, v0],
            [0.1, 0.12],
        );
    }
    CABIN.cuboid(
        s,
        C(0x5a5954),
        [a, b],
        [RIDGE[1] - 0.02, RIDGE[1] + 0.03],
        [RIDGE[0] - 0.1, RIDGE[0] + 0.1],
    );
    for (u, v) in [(-8.2, 10.0), (-6.5, 8.2)] {
        let c = CABIN.p3(u, 0.0, v);
        let y = EAVES + (2.0 * RIDGE[0] - v) * SLOPE;
        drum(s, GREY, [c.x, c.z], (y - 0.1, 0.09), (y + 0.45, 0.09), 8, 0.0);
        drum(s, GREY, [c.x, c.z], (y + 0.4, 0.16), (y + 0.5, 0.05), 8, 0.0);
    }
}

fn porch(s: &mut Scene) {
    for u in POSTS {
        CABIN.cuboid(
            s,
            C(0xb39468),
            [u - 0.08, u + 0.08],
            [YARD - 0.4, EAVES + 0.12],
            [0.28, 0.44],
        );
        for way in [-1.0, 1.0] {
            if (u + way * 0.6).abs() < 10.0 {
                stick(
                    s,
                    &CABIN,
                    C(0xb39468),
                    [u, 37.55, 0.36],
                    [u + way * 0.5, 38.05, 0.36],
                    [0.08, 0.08],
                );
            }
        }
    }
    CABIN.cuboid(
        s,
        C(0xa3835a),
        [-10.2, 10.2],
        [EAVES - 0.02, EAVES + 0.17],
        [0.29, 0.43],
    );
    // The feet of the porch, dark behind.
    CABIN.cuboid(s, C(0x33291f), [-9.9, 9.9], [YARD - 0.1, FLOOR - 0.26], [2.3, 2.42]);
    CABIN.cuboid(s, PINE, [-11.9, DECK[0]], [FLOOR - 0.24, FLOOR - 0.02], [0.2, 0.25]);
    for u in [-8.4, -5.2, -2.2, 3.4, 5.0, 8.2] {
        CABIN.cuboid(
            s,
            C(0xb39468),
            [u - 0.07, u + 0.07],
            [YARD - 0.2, FLOOR - 0.2],
            [0.3, 0.44],
        );
    }
    for [a, b] in rails() {
        let (p, q) = (CABIN.p3(a[0], a[1], a[2]), CABIN.p3(b[0], b[1], b[2]));
        for (y, tall) in [(0.95, 0.05), (0.86, 0.09), (0.12, 0.09)] {
            beam(
                s,
                C(0x9c7d55),
                p + Vec3::Y * (y - 0.02),
                q + Vec3::Y * (y - 0.02),
                [0.06, tall],
            );
        }
        let count = (p.distance(q) / 0.16).round() as usize;
        for i in 0..=count {
            let c = p.lerp(q, i as f32 / count as f32);
            let half = if i % 12 == 0 || i == count { 0.045 } else { 0.018 };
            cube(
                s,
                C(0x9c7d55),
                [c.x - half, c.x + half],
                [c.y + if half > 0.04 { -0.6 } else { 0.1 }, c.y + 0.9],
                [c.z - half, c.z + half],
            );
        }
    }
    // The heavy boards of the doors and of the shutters beside the front windows.
    let f = CABIN.facing(WALLS[1] - 0.05);
    for u in WINDOWS {
        for way in [-1.0, 1.0] {
            let m = u + way * 0.88;
            for i in 0..3 {
                slab(
                    s,
                    [PLANK, C(0x9d7345)][i % 2],
                    f,
                    [m - 0.24 + 0.16 * i as f32, m - 0.09 + 0.16 * i as f32],
                    [FLOOR + 0.72, FLOOR + 2.22],
                    [0.0, 0.03],
                );
            }
        }
    }
    // The flag.
    let p = CABIN_FLAG;
    grounds::flag(s, p, map::ground(p), 9.2, vec2(0.9, 0.45));
    let y = map::ground(p);
    let f = Face::new(up2(p, 0.0), CABIN.turned(Vec2::X));
    slab(s, C(0xd6d3c9), f, [-0.75, 0.75], [y - 0.2, y + 0.08], [-0.75, 0.75]);
}
pub const CABIN_FLAG: Vec2 = vec2(558.7, -1842.3);

fn bank(s: &mut Scene) {
    let ink = C(0xb4aea0);
    for w in BANK.windows(2) {
        let [a, b] = [w[0], w[1]].map(|[u, v]| CABIN.at(u, v));
        for (a, b) in outdoors::pieces(&[a, b], 1.0) {
            let deck = a.midpoint(b).distance(CABIN.at(12.35, 1.1)) < 1.3;
            let tops = [a, b].map(|p| if deck { top(p).min(FLOOR - 0.25) } else { top(p) });
            let side = (b - a).normalize().perp() * 0.12;
            let at = |p: Vec2, y: f32| up2(p, y);
            for n in [-1.0, 1.0] {
                sheet3(
                    s,
                    ink,
                    &[
                        at(a + side * n, 33.2),
                        at(b + side * n, 33.2),
                        at(b + side * n, tops[1]),
                        at(a + side * n, tops[0]),
                    ],
                    at(a.midpoint(b) + side * n * 1e4, 35.0),
                );
            }
            sheet3(
                s,
                C(0xc2bdb0),
                &[
                    at(a - side, tops[0]),
                    at(b - side, tops[1]),
                    at(b + side, tops[1]),
                    at(a + side, tops[0]),
                ],
                at(a, 1e4),
            );
        }
    }
}
