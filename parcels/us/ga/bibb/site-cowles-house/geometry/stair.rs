//! The winding stair behind the arch of the hall. It hangs free round its well, from the lower floor to the dome.
//!
//! A photo of 1971 shows it: it starts at the left behind the arch, goes round by the back, and has a door to the part behind the
//! house under it. There it also goes down, to a cellar that no source shows, which is left out. How it reaches the dome is a guess.

use super::rooms::{ARCH, HEAD, LEFT, RIGHT, RISE, SIDE_DOOR, WAY, WAY_UP};
use super::*;
use crate::city::world::kit::wound;

const PLASTER: Ink = C(0xe4dfd0);
const TRIM: Ink = C(0xf1eee4);
const RAIL: Ink = C(0x2e1b12);
const UPPER: f32 = FLOOR + RISE;
const GALLERY: f32 = 50.0;
/// The ceiling of the stair's room, with the round hole under the dome.
const CEILING: f32 = 49.7;
/// The middle of the well is under the dome. The room is square, and the well and the hole over it are round.
const HUB: [f32; 2] = [(LEFT + RIGHT) / 2.0, ARCH + HALF];
const HALF: f32 = (RIGHT - LEFT) / 2.0;
const WELL: f32 = 1.1;
const HOLE: f32 = 2.08;
/// Where the wall at the back starts.
pub const END: f32 = ARCH + HALF * 2.0;

/// A flight round the well: the angles of its foot and its head in degrees, from the front to the left and round by the back, its
/// heights, and how many risers it has.
struct Flight {
    from: f32,
    to: f32,
    y: [f32; 2],
    risers: usize,
}
const FLIGHTS: [Flight; 2] = [
    Flight {
        from: 45.0,
        to: 270.0,
        y: [FLOOR, UPPER],
        risers: 26,
    },
    Flight {
        from: 387.0,
        to: 621.0,
        y: [UPPER, GALLERY],
        risers: 27,
    },
];
/// The floors round the well, from and to in degrees. The rest is open over the flight that comes up there.
const RINGS: [([f32; 2], f32, f32); 2] = [([270.0, 513.0], UPPER, 0.35), ([621.0, 873.0], GALLERY, 0.3)];

impl Flight {
    fn treads(&self) -> impl Iterator<Item = ([f32; 2], f32)> + '_ {
        let n = self.risers - 1;
        let at = move |k: usize| self.from + (self.to - self.from) * k as f32 / n as f32;
        (0..n).map(move |k| ([at(k), at(k + 1)], self.y[0] + self.rise() * (k + 1) as f32))
    }
    fn rise(&self) -> f32 {
        (self.y[1] - self.y[0]) / self.risers as f32
    }
}

pub fn at([u, v]: [f32; 2]) -> Vec2 {
    Vec2::new(FRONT - v, MIDDLE - u)
}
fn p3(p: [f32; 2], y: f32) -> Vec3 {
    let p = at(p);
    Vec3::new(p.x, y, p.y)
}
fn outline(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(corners.iter().map(|&p| at(p).into()).collect())
}
fn plan([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    outline(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
}
fn polar(degrees: f32, r: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [HUB[0] - r * sin, HUB[1] - r * cos]
}
fn spot(degrees: f32, r: f32, y: f32) -> Vec3 {
    p3(polar(degrees, r), y)
}
/// Where the last flight goes into the round shaft to the dome, and where it ends, in degrees.
const SHAFT: [f32; 2] = [513.0, 621.0];
/// How far the wall is at an angle: that of the square room, or that of the round shaft where the last flight comes to its ceiling.
fn wall(degrees: f32, y: f32) -> f32 {
    if y > 47.8 {
        return HOLE;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    (HALF - 0.01) / sin.abs().max(cos.abs())
}
/// A piece of a floor round the well.
fn piece([a, b]: [f32; 2], y: f32) -> Vec<[f32; 2]> {
    outline(&[
        polar(a, WELL),
        polar(a, wall(a, y)),
        polar(b, wall(b, y)),
        polar(b, WELL),
    ])
}
/// Lets a piece reach a little under the next one, as one falls through a seam.
fn lapped([a, b]: [f32; 2]) -> [f32; 2] {
    [a, b + 0.6]
}
/// Cuts a part of a circle in pieces, with a cut in each corner of the room.
fn parts([a, b]: [f32; 2], every: f32) -> impl Iterator<Item = [f32; 2]> {
    let n = ((b - a) / every).round();
    (0..n as usize).map(move |i| [a + (b - a) * i as f32 / n, a + (b - a) * (i + 1) as f32 / n])
}
fn all_round() -> impl Iterator<Item = [f32; 2]> {
    parts([0.0, 360.0], 9.0)
}

/// The whole room of the stair.
pub fn room() -> Vec<[f32; 2]> {
    plan([LEFT, ARCH, RIGHT, END])
}
/// The wall at the back.
pub fn back() -> Vec<[f32; 2]> {
    plan([LEFT, END, RIGHT, FRONT - BACK])
}

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(room(), FLOOR, 0.2, Mat::Bark, Mat::Trim);
    // Under the ways to the rooms, as one would fall through the seams.
    for (y, half) in [(FLOOR, WAY), (UPPER, WAY_UP)] {
        m.floor(
            plan([-half - 0.05, ARCH - 0.36, half + 0.05, ARCH + 0.02]),
            y + 0.004,
            0.1,
            Mat::Bark,
            Mat::Trim,
        );
        m.floor(
            plan([RIGHT - 0.02, SIDE_DOOR - 0.52, RIGHT + 0.36, SIDE_DOOR + 0.52]),
            y + 0.004,
            0.1,
            Mat::Bark,
            Mat::Trim,
        );
    }
    for (ring, y, thick) in RINGS {
        for p in parts(ring, 9.0) {
            m.floor(piece(lapped(p), y), y, thick, Mat::Bark, Mat::Trim);
        }
    }
    for flight in &FLIGHTS {
        for (p, y) in flight.treads() {
            m.floor(piece(lapped(p), y), y, 0.19, Mat::Bark, Mat::Trim);
        }
    }
    // The balcony over the front door.
    m.floor(
        plan([-1.34, -0.9, 1.34, 0.02]),
        UPPER - 0.006,
        0.014,
        Mat::Concrete,
        Mat::Concrete,
    );
    for (p, y, lumens, reach) in [
        (HUB, FLOOR + 3.6, 24_000.0, 7.0),
        (HUB, UPPER + 3.4, 24_000.0, 7.0),
        ([0.0, 3.4], FLOOR + 2.6, 30_000.0, 8.0),
    ] {
        m.light(at(p), y, lumens, reach);
    }
    m
});

/// Dark balusters under a hand rail from one place to another, both at floor height.
fn railing(s: &mut Scene, a: Vec3, b: Vec3, count: usize) {
    let along = (b - a).normalize();
    let level = along.with_y(0.0).normalize();
    let up = level.cross(Vec3::Y).cross(along).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    ink(s, RAIL, |batch| {
        batch.tilted_block(
            (a + b) / 2.0 + Vec3::Y * 0.88,
            along,
            up,
            Vec3::new(a.distance(b) + 0.03, 0.055, 0.075),
        )
    });
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        block(s, RAIL, p + Vec3::Y * 0.44, level, Vec3::new(0.026, 0.86, 0.026));
    }
}

fn newel(s: &mut Scene, degrees: f32, y: f32) {
    let p = spot(degrees, WELL + 0.05, y);
    lathe(
        s,
        RAIL,
        [p.x, p.z],
        &[
            (y, 0.07),
            (y + 0.1, 0.07),
            (y + 0.16, 0.04),
            (y + 0.84, 0.035),
            (y + 0.86, 0.1),
            (y + 0.92, 0.1),
            (y + 0.95, 0.03),
        ],
        10,
        0.0,
    );
}

/// The arch in the hall: what is between its curve and the top of the opening, its moulding, and the fluted pillars that carry it.
fn archway(s: &mut Scene, half: f32, [foot, spring, top]: [f32; 3]) {
    const WIDE: f32 = 0.3;
    let rise = top - 0.06 - spring;
    // From the stair, and from the hall.
    for (v, out) in [(ARCH + 0.012, 1.0), (ARCH - 0.256, -1.0)] {
        let f = Face::new(p3([0.0, v], 0.0), Vec3::NEG_X * out);
        let curve = |more: f32| arch(0.0, half + more, spring, rise + more, 12);
        band(s, TRIM, f, &curve(-0.01), &curve(0.2), [-0.005, 0.05]);
        band(s, TRIM, f, &curve(0.13), &curve(0.2), [0.05, 0.075]);
        for way in [-1.0, 1.0] {
            let u = |a: f32, b: f32| {
                let (a, b) = (way * (half + a), way * (half + b));
                [a.min(b), a.max(b)]
            };
            slab(s, TRIM, f, u(0.0, WIDE), [foot, spring], [-0.005, 0.05]);
            slab(s, TRIM, f, u(-0.02, WIDE + 0.04), [foot, foot + 0.34], [0.0, 0.085]);
            for k in 0..5 {
                let a = 0.045 + k as f32 * 0.045;
                slab(
                    s,
                    C(0xd9d4c6),
                    f,
                    u(a, a + 0.018),
                    [foot + 0.42, spring - 0.42],
                    [0.05, 0.053],
                );
            }
            for (y, more) in [([-0.36, -0.31], 0.02), ([-0.13, -0.06], 0.05), ([-0.06, 0.0], 0.09)] {
                slab(
                    s,
                    TRIM,
                    f,
                    u(-0.02, WIDE + more),
                    [spring + y[0], spring + y[1]],
                    [0.0, 0.05 + more],
                );
            }
        }
    }
    // The inner side of the arch, down to its curve.
    let f = Face::new(p3([0.0, ARCH + 0.01], 0.0), Vec3::NEG_X);
    let curve = arch(0.0, half - 0.01, spring, rise - 0.01, 12);
    for w in curve.windows(2) {
        prism(
            s,
            TRIM,
            f,
            &[w[0], w[1], [w[1][0], top + 0.02], [w[0][0], top + 0.02]],
            [-0.262, 0.0],
        );
    }
}

/// The front door from the hall: its frame, the fan of looped glass over it, and the patterned lights at its sides.
fn front_door(s: &mut Scene) {
    let f = Face::new(p3([0.0, 0.254], 0.0), Vec3::NEG_X);
    let (glass, dark, gold) = (C(0x5a6a72), C(0x3c4a50), C(0xb9a878));
    slab(s, TRIM, f, [-1.42, 1.42], [FLOOR + 3.66, FLOOR + 3.84], [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        let u = |a: f32, b: f32| [(way * a).min(way * b), (way * a).max(way * b)];
        slab(s, TRIM, f, u(1.28, 1.42), [FLOOR, FLOOR + 3.66], [0.0, 0.04]);
        slab(s, TRIM, f, u(0.86, 1.2), [FLOOR + 0.12, FLOOR + 0.68], [0.0, 0.025]);
        slab(s, TRIM, f, u(0.91, 1.15), [FLOOR + 0.86, FLOOR + 2.56], [0.0, 0.03]);
        slab(s, TRIM, f, u(0.91, 1.15), [FLOOR + 2.74, FLOOR + 3.42], [0.0, 0.03]);
        for (y, high) in [(0.9, 0.4), (1.31, 0.4), (1.72, 0.4), (2.13, 0.4), (2.78, 0.6)] {
            slab(s, glass, f, u(0.95, 1.11), [FLOOR + y, FLOOR + y + high], [0.03, 0.034]);
            disc(s, gold, f, [way * 1.03, FLOOR + y + high / 2.0], 0.055, 0.036);
            disc(s, dark, f, [way * 1.03, FLOOR + y + high / 2.0], 0.03, 0.038);
        }
    }
    let foot = 43.32;
    let line = |r: f32| arch(0.0, r, foot, r, 14);
    slab(s, TRIM, f, [-0.78, 0.78], [foot - 0.1, foot], [0.0, 0.05]);
    poly(s, dark, f, &line(0.62), 0.01);
    band(s, TRIM, f, &line(0.62), &line(0.76), [0.0, 0.05]);
    for (u, v, r) in [(0.0, 0.33, 0.2), (-0.34, 0.24, 0.17), (0.34, 0.24, 0.17)] {
        ring(s, TRIM, f, [u, foot + v], r - 0.02, r + 0.015, [0.01, 0.03]);
    }
}

/// The round ornament in the ceiling of the hall, and the lamp of cut glass on its chain.
fn medallion(s: &mut Scene) {
    let y = FLOOR + 4.0;
    let p = at([0.0, 3.4]);
    let ring_at = |a: f32, r: f32, y: f32| {
        let (sin, cos) = a.to_radians().sin_cos();
        Vec3::new(p.x + r * sin, y, p.y + r * cos)
    };
    for (r, paint, down) in [([0.56, 0.68], TRIM, 0.035), ([0.0, 0.14], TRIM, 0.05)] {
        for [a, b] in all_round() {
            let under = [
                ring_at(a, r[0], y - down),
                ring_at(a, r[1], y - down),
                ring_at(b, r[1], y - down),
                ring_at(b, r[0], y - down),
            ];
            sheet3(s, paint, &under, under[0] - Vec3::Y * 900.0);
            let edge = [
                ring_at(a, r[1], y),
                ring_at(b, r[1], y),
                ring_at(b, r[1], y - down),
                ring_at(a, r[1], y - down),
            ];
            sheet3(s, paint, &edge, ring_at((a + b) / 2.0, 900.0, y));
        }
    }
    for i in 0..16 {
        let a = i as f32 * 22.5;
        let leaf = [
            ring_at(a, 0.15, y - 0.02),
            ring_at(a - 7.0, 0.42, y - 0.02),
            ring_at(a, 0.54, y - 0.02),
            ring_at(a + 7.0, 0.42, y - 0.02),
        ];
        sheet3(s, C(0xd5cfbe), &leaf, leaf[0] - Vec3::Y * 900.0);
    }
    let (brass, spot) = (C(0x6b5533), [p.x, p.y]);
    drum(s, brass, spot, (y - 1.05, 0.012), (y - 0.05, 0.012), 6, 0.0);
    lathe(
        s,
        brass,
        spot,
        &[(y - 1.24, 0.17), (y - 1.2, 0.17), (y - 1.1, 0.06), (y - 1.03, 0.02)],
        12,
        0.0,
    );
    lathe(
        s,
        M(Mat::LitGlass),
        spot,
        &[(y - 1.62, 0.05), (y - 1.57, 0.14), (y - 1.42, 0.2), (y - 1.24, 0.15)],
        12,
        0.0,
    );
}

/// The dome from inside: the round wall under it, its shell, and the ring of glass at the top.
fn dome(s: &mut Scene) {
    let mut last = (CEILING, HOLE);
    for (y, r) in [
        (51.6, HOLE),
        (51.86, 2.0),
        (52.26, 1.8),
        (52.7, 1.4),
        (53.05, 0.9),
        (53.18, 0.63),
    ] {
        for [a, b] in all_round() {
            let side = [
                spot(a, last.1, last.0),
                spot(b, last.1, last.0),
                spot(b, r, y),
                spot(a, r, y),
            ];
            sheet3(s, PLASTER, &side, p3(HUB, 45.0));
        }
        last = (y, r);
    }
    for [a, b] in all_round() {
        let side = [
            spot(a, 0.63, 53.18),
            spot(b, 0.63, 53.18),
            spot(b, 0.63, 53.55),
            spot(a, 0.63, 53.55),
        ];
        sheet3(s, M(Mat::Glass), &side, p3(HUB, 53.3));
        let top = [spot(a, 0.63, 53.54), spot(b, 0.63, 53.54), p3(HUB, 53.54)];
        sheet3(s, PLASTER, &top, p3(HUB, -900.0));
        // The ceiling round the hole.
        let under = [
            spot(a, HOLE, CEILING),
            spot(a, wall(a, FLOOR), CEILING),
            spot(b, wall(b, FLOOR), CEILING),
            spot(b, HOLE, CEILING),
        ];
        sheet3(s, PLASTER, &under, under[0] - Vec3::Y * 900.0);
    }
}

/// The wall round the last flight, where it comes up under the ceiling.
fn shaft(s: &mut Scene) {
    let foot = |a: f32| UPPER + (a - FLIGHTS[1].from) / 9.0 * FLIGHTS[1].rise() - 0.2;
    for [a, b] in parts(SHAFT, 9.0) {
        let side = |r: f32| {
            [
                spot(a, r, foot(a)),
                spot(b, r, foot(b)),
                spot(b, r, CEILING),
                spot(a, r, CEILING),
            ]
        };
        sheet3(s, PLASTER, &side(HOLE - 0.004), p3(HUB, 48.0));
        sheet3(s, PLASTER, &side(HOLE + 0.004), spot((a + b) / 2.0, 900.0, 48.0));
    }
    let a = SHAFT[0];
    let end = [
        spot(a, HOLE, foot(a) - 0.02),
        spot(a, wall(a, FLOOR), foot(a) - 0.02),
        spot(a, wall(a, FLOOR), CEILING),
        spot(a, HOLE, CEILING),
    ];
    sheet3(s, PLASTER, &end, spot(a - 40.0, 3.0, 48.0));
    sheet3(s, PLASTER, &end, spot(a + 40.0, 3.0, 48.0));
}

pub fn draw(s: &mut Scene) {
    MODEL.draw(s);
    shaft(s);
    for flight in &FLIGHTS {
        let rise = flight.rise();
        for ([a, b], y) in flight.treads() {
            // The smooth underside, and the board that covers the ends of the treads.
            let (low, next) = (y - rise - 0.195, y - 0.195);
            let under = [
                spot(a, WELL - 0.012, low),
                spot(a, wall(a, y), low),
                spot(b, wall(b, y), next),
                spot(b, WELL - 0.012, next),
            ];
            sheet3(s, PLASTER, &under, under[0] - Vec3::Y * 900.0);
            let end = [
                spot(a, WELL - 0.012, low),
                spot(b, WELL - 0.012, next),
                spot(b, WELL - 0.012, y + 0.006),
                spot(a, WELL - 0.012, y + 0.006),
            ];
            sheet3(s, TRIM, &end, p3(HUB, y));
            railing(
                s,
                spot(a, WELL + 0.05, y - rise * 0.5),
                spot(b, WELL + 0.05, y + rise * 0.5),
                2,
            );
        }
        newel(s, flight.from - 1.6, flight.y[0]);
    }
    for (ring, y, thick) in RINGS {
        for [a, b] in parts(ring, 9.0) {
            railing(s, spot(a, WELL + 0.05, y), spot(b, WELL + 0.05, y), 2);
            let edge = [
                spot(a, WELL - 0.012, y - thick - 0.03),
                spot(b, WELL - 0.012, y - thick - 0.03),
                spot(b, WELL - 0.012, y + 0.006),
                spot(a, WELL - 0.012, y + 0.006),
            ];
            sheet3(s, TRIM, &edge, p3(HUB, y));
        }
        let end = ring[1] - 1.2;
        railing(s, spot(end, WELL + 0.06, y), spot(end, wall(end, y) - 0.03, y), 8);
        newel(s, end, y);
    }
    // The wall at the back, with a shut door to the part behind the house.
    let f = Face::new(p3([0.0, END - 0.006], 0.0), Vec3::X);
    // Its `u` goes the other way.
    slab(s, PLASTER, f, [-RIGHT, -LEFT], [FLOOR - 0.1, CEILING], [-0.004, 0.0]);
    let u = -1.0;
    slab(s, TRIM, f, [u - 0.62, u + 0.62], [FLOOR, FLOOR + 2.32], [0.0, 0.03]);
    slab(
        s,
        WHITE,
        f,
        [u - 0.48, u + 0.48],
        [FLOOR + 0.01, FLOOR + 2.18],
        [0.03, 0.045],
    );
    for (a, b) in [(-0.38, -0.05), (0.05, 0.38)] {
        for y in [[0.15, 0.9], [1.05, 2.05]] {
            slab(s, TRIM, f, [u + a, u + b], y.map(|y| FLOOR + y), [0.045, 0.052]);
        }
    }
    archway(s, WAY, [FLOOR, FLOOR + 2.95, FLOOR + HEAD[0]]);
    front_door(s);
    medallion(s);
    dome(s);
}
