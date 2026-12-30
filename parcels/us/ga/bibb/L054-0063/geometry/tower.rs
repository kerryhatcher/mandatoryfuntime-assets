//! The round tower: its wall, its arched door to the outside and arch to the big room, and its floor of flagstones.

use super::*;

pub const MIDDLE: Vec2 = Vec2::new(1.74, 2.38);
/// The faces of its wall inside and outside, and its top.
const INNER: f32 = 1.77;
const OUTER: f32 = 1.96;
const TOP: f32 = 44.85;
const ROOM: f32 = 42.8;
const SIDES: usize = 40;

/// Openings, in degrees from the way of `u` to that of `v`: from, to, foot, top, and how much of that is an arch.
struct Way {
    from: f32,
    to: f32,
    y: [f32; 2],
    rise: f32,
}

const FRONT_DOOR: Way = Way {
    from: 221.0,
    to: 257.0,
    y: [FLOOR - 0.02, FLOOR + 2.4],
    rise: 0.55,
};
const TO_ROOM: Way = Way {
    from: 71.0,
    to: 105.0,
    y: [FLOOR - 0.02, FLOOR + 2.45],
    rise: 0.5,
};
const TO_DRESSING: Way = Way {
    from: 15.0,
    to: 44.0,
    y: [FLOOR - 0.02, DOOR],
    rise: 0.0,
};
const WINDOWS: [Way; 2] = [
    Way {
        from: 157.0,
        to: 186.0,
        y: [SILL, LINTEL],
        rise: 0.0,
    },
    Way {
        from: 295.0,
        to: 325.0,
        y: [SILL, LINTEL],
        rise: 0.0,
    },
];

fn ways() -> [&'static Way; 5] {
    [&TO_DRESSING, &TO_ROOM, &WINDOWS[0], &FRONT_DOOR, &WINDOWS[1]]
}

fn at(degrees: f32, r: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [MIDDLE.x + r * cos, MIDDLE.y + r * sin]
}

/// The pieces of the wall: from and to in degrees, and their feet and tops at both ends.
fn pieces() -> Vec<([f32; 2], [[f32; 2]; 2])> {
    let mut found = Vec::new();
    let mut from: f32 = 15.0;
    let solid = |found: &mut Vec<_>, a: f32, b: f32| {
        let parts = ((b - a) / (360.0 / SIDES as f32)).ceil().max(1.0) as usize;
        for i in 0..parts {
            let p = |i: usize| a + (b - a) * i as f32 / parts as f32;
            found.push(([p(i), p(i + 1)], [[FOOT, TOP]; 2]));
        }
    };
    for way in ways() {
        if way.from > from + 0.1 {
            solid(&mut found, from, way.from);
        }
        const PARTS: usize = 8;
        let middle = (way.from + way.to) / 2.0;
        for i in 0..PARTS {
            let p = |i: usize| way.from + (way.to - way.from) * i as f32 / PARTS as f32;
            let head = |a: f32| {
                way.y[1]
                    - way.rise
                        * (1.0
                            - (1.0 - ((a - middle) / (way.to - way.from) * 2.0).powi(2))
                                .max(0.0)
                                .sqrt())
            };
            let (a, b) = (p(i), p(i + 1));
            found.push(([a, b], [[head(a), TOP], [head(b), TOP]]));
            found.push(([a, b], [[FOOT, way.y[0]]; 2]));
        }
        from = way.to;
    }
    solid(&mut found, from, 15.0 + 360.0);
    found
}

/// The face over an opening, from its left as seen from outside, and half its width.
fn chord(way: &Way, r: f32) -> (Face, f32) {
    SITE.between(at(way.from, r), at(way.to, r))
}

pub fn doors() -> Vec<Door> {
    let flat = |v: Vec3| Vec2::new(v.x, v.z);
    let hang = |way: &Way, id, label, mat, panes, left: bool, back: bool, height: f32| {
        let (f, half) = chord(way, if back { INNER } else { OUTER - 0.04 });
        Door {
            id,
            label,
            hinge: f.p(if left { 0.05 - half } else { half - 0.05 }, FLOOR, 0.0),
            along: flat(f.right) * if left { 1.0 } else { -1.0 },
            into: flat(f.out) * if back { -1.0 } else { 1.0 },
            width: half * 2.0 - 0.1,
            height,
            mat,
            panes,
            open: false,
        }
    };
    vec![
        hang(
            &FRONT_DOOR,
            "porter_tower",
            "Owners' door",
            Mat::BrownShingle,
            2,
            false,
            true,
            1.84,
        ),
        hang(
            &TO_DRESSING,
            "porter_dressing",
            "Dressing room",
            Mat::BrownShingle,
            0,
            true,
            false,
            2.03,
        ),
    ]
}

pub fn build(m: &mut Model) {
    m.floor(
        SITE.outline(&(0..24).map(|i| at(i as f32 * 15.0, INNER + 0.1)).collect::<Vec<_>>()),
        FLOOR + 0.004,
        0.3,
        Mat::Charcoal,
        Mat::Concrete,
    );
    for door in doors() {
        m.stops(&door, true);
    }
    // Two round steps of flagstone before the door.
    for (r, y) in [(1.0, FLOOR - 0.3), (0.72, FLOOR - 0.13)] {
        let [u, v] = at(239.0, OUTER + 0.12);
        m.floor(outdoors::round(SITE.at(u, v), r, 20), y, 0.5, Mat::Stone, Mat::RedBrick);
    }
    m.light(SITE.at(MIDDLE.x, MIDDLE.y), ROOM - 0.35, 14_000.0, 6.0);
}

pub fn draw(s: &mut Scene) {
    let place = |a: f32, r: f32, y: f32| {
        let [u, v] = at(a, r);
        SITE.p3(u, y, v)
    };
    let out = |a: f32| {
        let (sin, cos) = a.to_radians().sin_cos();
        SITE.turned(Vec2::new(cos, sin))
    };
    let plaster = C(0xa5a294);
    for ([a, b], [[l0, h0], [l1, h1]]) in pieces() {
        let n = out((a + b) / 2.0);
        quad(
            s,
            WASHED,
            [
                place(b, OUTER, l1),
                place(a, OUTER, l0),
                place(a, OUTER, h0),
                place(b, OUTER, h1),
            ],
            n,
        );
        quad(
            s,
            plaster,
            [
                place(a, INNER, l0),
                place(b, INNER, l1),
                place(b, INNER, h1),
                place(a, INNER, h0),
            ],
            -n,
        );
        // Over and under the openings.
        if l0 > FOOT + 0.01 || l1 > FOOT + 0.01 {
            quad(
                s,
                TIMBER,
                [
                    place(a, INNER, l0),
                    place(b, INNER, l1),
                    place(b, OUTER, l1),
                    place(a, OUTER, l0),
                ],
                Vec3::NEG_Y,
            );
        }
        if h0 < TOP {
            quad(
                s,
                TIMBER,
                [
                    place(a, INNER, h0),
                    place(b, INNER, h1),
                    place(b, OUTER, h1),
                    place(a, OUTER, h0),
                ],
                Vec3::Y,
            );
        }
    }
    for way in ways() {
        for (a, side) in [(way.from, 90.0), (way.to, -90.0)] {
            quad(
                s,
                TIMBER,
                [
                    place(a, INNER, way.y[0]),
                    place(a, OUTER, way.y[0]),
                    place(a, OUTER, way.y[1] - way.rise),
                    place(a, INNER, way.y[1] - way.rise),
                ],
                out(a + side),
            );
        }
        // A frame of timber on both faces, which bends with the wall.
        const PARTS: usize = 12;
        let middle = (way.from + way.to) / 2.0;
        let half = (way.to - way.from) / 2.0;
        for (r, proud, wide) in [(OUTER, 0.03_f32, 3.4), (INNER, -0.03, 4.0)] {
            let line = |more: f32| -> Vec<[f32; 2]> {
                let h = half + more;
                let spring = way.y[1] - way.rise;
                let foot = if way.y[0] > FLOOR {
                    way.y[0] - more * 0.034
                } else {
                    way.y[0]
                };
                let arc = (0..=PARTS).map(|i| {
                    let t = i as f32 / PARTS as f32 * 2.0 - 1.0;
                    let up = if way.rise > 0.0 {
                        (way.rise + more * 0.034) * (1.0 - t * t).max(0.0).sqrt()
                    } else {
                        more * 0.034
                    };
                    [middle + t * h, spring + up]
                });
                [[middle - h, foot]]
                    .into_iter()
                    .chain(arc)
                    .chain([[middle + h, foot]])
                    .collect()
            };
            let (near, far) = (line(0.0), line(wide));
            let mut rings: Vec<[[f32; 2]; 4]> = (1..near.len())
                .map(|i| [near[i - 1], near[i], far[i], far[i - 1]])
                .collect();
            if way.y[0] > FLOOR {
                rings.extend((0..6).map(|i| {
                    let p = |i: usize| way.from + (way.to - way.from) * i as f32 / 6.0;
                    [
                        [p(i), way.y[0] - 0.1],
                        [p(i + 1), way.y[0] - 0.1],
                        [p(i + 1), way.y[0]],
                        [p(i), way.y[0]],
                    ]
                }));
            }
            for q in rings {
                let n = out(q.iter().map(|p| p[0]).sum::<f32>() / 4.0) * proud.signum();
                let corners = q.map(|[a, y]| place(a, r + proud, y));
                sheet3(
                    s,
                    if r == OUTER { TIMBER } else { DARK },
                    &corners,
                    corners[0] + n * 100.0,
                );
            }
        }
    }
    for way in &WINDOWS {
        let (f, half) = chord(way, OUTER - 0.05);
        walls::casement(s, f, &Gap::new(0.0, half, way.y, 0.0), 0.02, 2, [TIMBER, DARK]);
    }
    // Glass in the arch over the door.
    let (f, half) = chord(&FRONT_DOOR, INNER + 0.06);
    let arch: Vec<_> = Gap::new(0.0, half, FRONT_DOOR.y, FRONT_DOOR.rise)
        .head(0.0)
        .into_iter()
        .filter(|p| p[1] > FLOOR + 1.84)
        .collect();
    poly(s, GLASS, f, &arch, 0.0);
    poly(
        s,
        GLASS,
        Face {
            right: -f.right,
            out: -f.out,
            ..f
        },
        &arch,
        0.0,
    );
    slab(s, TIMBER, f, [-half, half], [FLOOR + 1.84, FLOOR + 1.92], [-0.04, 0.04]);
    slab(
        s,
        TIMBER,
        f,
        [-0.03, 0.03],
        [FLOOR + 1.92, FRONT_DOOR.y[1]],
        [-0.03, 0.03],
    );
    // Bricks that show, a row of them on edge under a row of teeth, and clay on the foot.
    let mut dice = walls::Dice(1928);
    let mut laid = Vec::new();
    for _ in 0..650 {
        let (a, wide) = (360.0 * dice.roll(), 3.0 + 5.0 * dice.roll());
        let y = FLOOR + ((TOP - 0.6 - FLOOR) * dice.roll() / 0.075).floor() * 0.075;
        let (tall, proud) = (
            0.063 + 0.075 * (dice.roll() * 1.7).floor(),
            0.009 + 0.003 * (dice.roll() * 3.0).floor(),
        );
        let paint = BRICKS[(dice.roll() * 4.0) as usize % 4];
        let near = |w: &Way| {
            [0.0, 360.0]
                .iter()
                .any(|k| a + k + wide > w.from - 4.0 && a + k < w.to + 4.0)
                && y + tall > w.y[0] - 0.15
                && y < w.y[1] + 0.15
        };
        let r = [a, y, a + wide, y + tall];
        let alone = laid.iter().all(|o: &[f32; 4]| {
            [0.0, 360.0].iter().all(|k| r[2] + k < o[0] || r[0] + k > o[2]) || r[3] <= o[1] || r[1] >= o[3]
        });
        if alone && ways().into_iter().all(|w| !near(w)) {
            laid.push(r);
            shingle(s, paint, [a, a + wide], [y, y + tall], OUTER + proud);
        }
    }
    for i in 0..60 {
        let a = i as f32 * 6.0;
        shingle(
            s,
            BRICKS[i % 2 * 2],
            [a, a + 2.6],
            [TOP - 0.55, TOP - 0.42],
            OUTER + 0.05,
        );
        if i % 2 == 0 {
            shingle(
                s,
                BRICKS[(i / 2) % 4],
                [a, a + 4.0],
                [TOP - 0.36, TOP - 0.1],
                OUTER + 0.03,
            );
        }
    }
    let centre = SITE.at(MIDDLE.x, MIDDLE.y).to_array();
    drum(
        s,
        RED_CLAY,
        centre,
        (FOOT, OUTER + 0.02),
        (FLOOR - 0.16, OUTER + 0.02),
        SIDES,
        0.0,
    );
    // Flagstones, in rings.
    let stones = [C(0x3f454b), C(0x4c5157), C(0x363c43), C(0x56585a)];
    for (k, (r0, r1, count)) in [(0.0, 0.5, 5), (0.54, 1.12, 9), (1.16, 1.72, 13)]
        .into_iter()
        .enumerate()
    {
        for i in 0..count {
            let turn = k as f32 * 17.0;
            let (a, b) = (
                turn + 360.0 * i as f32 / count as f32,
                turn + 360.0 * (i + 1) as f32 / count as f32,
            );
            let (gap, bite) = (2.2 / (r1 + 0.1), 0.05 * dice.roll());
            let corners = [
                place(a + gap, r0 + bite, FLOOR + 0.012),
                place(b - gap, r0 + bite, FLOOR + 0.012),
                place(b - gap, r1 - bite, FLOOR + 0.012),
                place((a + b) / 2.0, r1, FLOOR + 0.012),
                place(a + gap, r1 - bite * 0.3, FLOOR + 0.012),
            ];
            sheet3(
                s,
                stones[(dice.roll() * 4.0) as usize % 4],
                &corners,
                corners[0] + Vec3::Y * 100.0,
            );
        }
    }
    // The ceiling, with a round moulding, and a lamp.
    let ceiling: Vec<_> = (0..SIDES)
        .map(|i| at(i as f32 * 360.0 / SIDES as f32, INNER + 0.02))
        .collect();
    SITE.level(s, CHALK, &ceiling, ROOM, false);
    for i in 0..SIDES {
        let (a, b) = (i as f32 * 360.0 / SIDES as f32, (i + 1) as f32 * 360.0 / SIDES as f32);
        quad(
            s,
            plaster,
            [
                place(a, INNER - 0.06, ROOM - 0.02),
                place(b, INNER - 0.06, ROOM - 0.02),
                place(b, INNER, ROOM - 0.14),
                place(a, INNER, ROOM - 0.14),
            ],
            (-out((a + b) / 2.0) - Vec3::Y).normalize(),
        );
    }
    drum(
        s,
        M(Mat::LitGlass),
        centre,
        (ROOM - 0.16, 0.12),
        (ROOM - 0.02, 0.18),
        12,
        0.0,
    );
    // The lantern over the door.
    let (f, _) = chord(&FRONT_DOOR, OUTER);
    crate::city::world::facade::wall_lantern(s, f, 0.0, FLOOR + 3.3);
}

/// A thin piece on the curve of the wall.
fn shingle(s: &mut Scene, paint: Ink, [a, b]: [f32; 2], [low, high]: [f32; 2], r: f32) {
    let place = |a: f32, r: f32, y: f32| {
        let [u, v] = at(a, r);
        SITE.p3(u, y, v)
    };
    let (sin, cos) = ((a + b) / 2.0).to_radians().sin_cos();
    let n = SITE.turned(Vec2::new(cos, sin));
    quad(
        s,
        paint,
        [place(b, r, low), place(a, r, low), place(a, r, high), place(b, r, high)],
        n,
    );
    for (y, up) in [(low, Vec3::NEG_Y), (high, Vec3::Y)] {
        quad(
            s,
            paint,
            [place(a, OUTER, y), place(b, OUTER, y), place(b, r, y), place(a, r, y)],
            up,
        );
    }
}
