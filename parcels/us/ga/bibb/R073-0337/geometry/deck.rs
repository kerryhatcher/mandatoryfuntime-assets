//! The levels of the deck. From the street one drives in on the east, up the west half to the north end, up the east
//! half back to the shops, and so round and round to the top.

use super::*;

/// The wall down the middle, how far north the ramps go, and where the lowest of them start.
const MID: [f32; 2] = [20.3, 20.6];
const TURN: f32 = 50.0;
const LOW: f32 = 21.5;
/// The stair tower in the corner by the drive.
const TOWER: [f32; 4] = [32.6, 9.1, EAST - 0.02, 15.4];
/// The heights at which the ramps leave the shops' decks, and those of the north end.
const TOP: f32 = 4.9;
const SECOND: f32 = 1.4;
const FIRST: f32 = -2.1;
const NORTHS: [f32; 3] = [3.3, -0.2, -3.7];

/// The ramps: on the east or not, from where to `TURN`, and their heights at both ends.
const RAMPS: [(bool, f32, f32, f32); 6] = [
    (true, SHOPS, TOP, NORTHS[0]),
    (false, SHOPS, SECOND, NORTHS[0]),
    (true, SHOPS, SECOND, NORTHS[1]),
    (false, LOW, FIRST, NORTHS[1]),
    (true, LOW, FIRST, NORTHS[2]),
    (false, LOW, FLOOR, NORTHS[2]),
];

/// Cars: where, and which level they are on, counted from the top. Those on top were there in the aerial photo.
const CARS: [(f32, f32, usize, f32); 23] = [
    (4.7, 56.8, 0, 90.0),
    (5.5, 45.0, 1, 90.0),
    (4.3, 39.0, 1, 270.0),
    (4.3, 36.2, 1, 90.0),
    (3.9, 33.4, 1, 90.0),
    (5.5, 28.0, 1, 90.0),
    (5.2, 25.0, 1, 270.0),
    (4.0, 22.2, 1, 90.0),
    (4.0, 19.3, 1, 90.0),
    (17.6, 36.2, 1, 90.0),
    (17.4, 33.4, 1, 270.0),
    (17.6, 28.0, 1, 90.0),
    (17.6, 22.0, 1, 90.0),
    (17.2, 17.5, 1, 270.0),
    (35.6, 48.0, 0, 90.0),
    (24.0, 39.0, 0, 270.0),
    (23.6, 32.7, 0, 90.0),
    (4.0, 45.0, 3, 90.0),
    (4.0, 33.5, 3, 270.0),
    (35.6, 30.0, 2, 90.0),
    (35.6, 35.8, 2, 270.0),
    (23.8, 41.0, 2, 90.0),
    (4.0, 38.0, 5, 90.0),
];

/// The height of a place on a ramp.
fn height(ramp: usize, v: f32) -> f32 {
    let (_, from, low, high) = RAMPS[ramp];
    low + (high - low) * ((v - from) / (TURN - from)).clamp(0.0, 1.0)
}

/// What a car stands on: its ramp, or the level north end beyond.
fn under(&(u, v, ramp, _): &(f32, f32, usize, f32)) -> (Vec3, Vec3) {
    let lean = if v > TURN {
        0.0
    } else {
        height(ramp, v + 0.5) - height(ramp, v - 0.5)
    };
    let up = Vec3::Y - Vec3::new(SITE.0.v.x, 0.0, SITE.0.v.y) * lean;
    (SITE.p3(u, height(ramp, v), v), up.normalize())
}

/// A low wall along a slope, in short level pieces: `at` gives the plan of each from how far along it is.
fn rail(
    m: &mut Model,
    mat: Mat,
    at: impl Fn(f32, f32) -> [f32; 4],
    [from, to]: [f32; 2],
    y: impl Fn(f32) -> f32,
    [below, over]: [f32; 2],
) {
    let count = ((to - from) / 1.2).ceil() as usize;
    for i in 0..count {
        let (a, b) = (
            from + (to - from) * i as f32 / count as f32,
            from + (to - from) * (i + 1) as f32 / count as f32,
        );
        let (p, q) = (y(a), y(b));
        firm(m, mat, at(a, b), [p.min(q) - below, p.max(q) + over]);
    }
}

pub fn build(m: &mut Model) {
    let (w, e, n) = (0.25, EAST - 0.25, NORTH - 0.25);
    let deck = |m: &mut Model, plan, y| m.floor(SITE.plan(plan), y, 0.3, Mat::Concrete, Mat::Concrete);
    deck(m, [w, 0.25, e, n], FLOOR);
    deck(m, [w, 0.25, e, SHOPS], TOP);
    deck(m, [w, 0.25, e, SHOPS], SECOND);
    deck(m, [w, SHOPS - 0.03, e, LOW], FIRST);
    for y in NORTHS {
        deck(m, [w, TURN, e, n], y);
    }
    for (east, from, low, high) in RAMPS {
        let (a, b) = if east { (MID[0] + 0.15, e) } else { (w, MID[0] + 0.15) };
        let u = (a + b) / 2.0;
        // The lowest lies on the ground floor.
        let y = if low == FLOOR { low + 0.02 } else { low };
        m.ramp(
            SITE.at(u, from),
            SITE.at(u, TURN),
            b - a,
            y,
            high,
            0.3,
            Mat::Concrete,
            Mat::Concrete,
        );
    }
    // The wall down the middle goes to the ground, but for the way under it by the shops.
    let middle = |a: f32, b: f32| [MID[0], a, MID[1], b];
    for i in 0..10 {
        let (a, b) = (LOW + 2.85 * i as f32, LOW + 2.85 * (i + 1) as f32);
        firm(m, Mat::Stone, middle(a, b), [FOOT, height(0, a) + 1.0]);
    }
    firm(m, Mat::Stone, middle(SHOPS, 18.4), [0.85, height(0, SHOPS) + 1.0]);
    firm(m, Mat::Stone, middle(18.4, LOW), [0.85, height(0, 18.4) + 1.0]);
    firm(
        m,
        Mat::Stone,
        [MID[0] - 0.1, SHOPS + 0.02, MID[1] + 0.1, SHOPS + 0.5],
        [FOOT, 0.85],
    );
    // Behind the shops, over them where the west ramp leaves, and under the first ramp on the east.
    firm(m, Mat::Stone, [0.28, 15.0, EAST - 0.28, 15.28], [FOOT, 1.12]);
    firm(m, Mat::Stone, [0.28, 15.0, MID[0], 15.28], [4.5, 5.9]);
    firm(
        m,
        Mat::Stone,
        [MID[1], LOW + 0.02, EAST - 0.28, LOW + 0.3],
        [FOOT, -2.42],
    );
    // The brick outside.
    let brick = Mat::OrangeBrick;
    let (west, east) = (
        |a: f32, b: f32| [0.0, a, 0.3, b],
        |a: f32, b: f32| [EAST - 0.3, a, EAST, b],
    );
    let edge = [0.45, 1.05];
    rail(m, brick, west, [0.3, SHOPS + 0.03], |_| TOP, edge);
    rail(m, brick, west, [0.3, SHOPS + 0.03], |_| SECOND, edge);
    rail(m, brick, east, [0.3, SHOPS + 0.03], |_| TOP, edge);
    rail(m, brick, east, [0.3, SHOPS + 0.03], |_| SECOND, edge);
    rail(m, brick, west, [SHOPS, TURN], |v| height(1, v), edge);
    rail(m, brick, west, [SHOPS, TURN], |v| height(3, v), edge);
    rail(m, brick, east, [SHOPS, TURN], |v| height(0, v), edge);
    rail(m, brick, east, [SHOPS, TURN], |v| height(2, v), edge);
    rail(m, brick, east, [SHOPS, LOW], |_| FIRST, [0.5, 1.05]);
    // The lowest level stands on the ground.
    for (at, from, ramp) in [
        (west as fn(f32, f32) -> [f32; 4], 0.3, 5),
        (east as fn(f32, f32) -> [f32; 4], LOW, 4),
    ] {
        rail(m, brick, at, [from, TURN], |v| height(ramp, v), [0.0, 1.05]);
        for i in 0..5 {
            let a = from + (TURN - from) * i as f32 / 5.0;
            let b = from + (TURN - from) * (i + 1) as f32 / 5.0;
            firm(m, brick, at(a, b), [FOOT, height(ramp, a).min(height(ramp, b))]);
        }
    }
    firm(m, brick, [EAST - 0.3, 0.3, EAST, 15.55], [FOOT, 0.95]);
    for y in NORTHS {
        let low = if y < -1.0 { y - FOOT } else { 0.45 };
        rail(m, brick, west, [TURN, NORTH - 0.3], |_| y, [low, 1.05]);
        rail(m, brick, east, [TURN, NORTH - 0.3], |_| y, [low, 1.05]);
        firm(m, brick, [0.0, NORTH - 0.3, EAST, NORTH], [y - low, y + 1.05]);
    }
    // Pillars of brick stand out from the sides.
    for v in [SHOPS + 0.05, 24.0, 32.4, 41.0, 49.0, 56.0, 62.4] {
        let top = if v > TURN { NORTHS[0] } else { height(0, v) } + 1.25;
        firm(m, brick, [EAST - 0.45, v - 0.35, EAST + 0.2, v + 0.35], [FOOT, top]);
        if v > 20.0 {
            firm(m, brick, [-0.12, v - 0.35, 0.45, v + 0.35], [FOOT, top.min(4.6)]);
        }
    }
    for u in [8.0, 16.0, 24.0, 31.0] {
        firm(
            m,
            brick,
            [u - 0.35, NORTH - 0.45, u + 0.35, NORTH + 0.15],
            [FOOT, NORTHS[0] + 1.25],
        );
    }
    firm(m, brick, TOWER, [FOOT, 8.7]);
    m.show(
        Mat::Slate,
        SITE.plan([TOWER[0] - 0.2, TOWER[1] - 0.2, TOWER[2] + 0.2, TOWER[3] + 0.2]),
        8.7,
        8.9,
    );
    // The air conditioners by the front, on the top.
    for v in [2.6, 4.2] {
        firm(m, Mat::Steel, [35.0, v, 36.3, v + 1.2], [TOP, TOP + 1.2]);
        firm(m, Mat::Steel, [36.4, v, 37.7, v + 1.2], [TOP, TOP + 1.2]);
    }
    // Lamps under each level.
    for (u, v, ramp) in [
        (10.0, 24.0, 3),
        (10.0, 42.0, 3),
        (29.5, 27.0, 2),
        (29.5, 44.0, 2),
        (10.0, 38.0, 5),
        (29.5, 40.0, 4),
    ] {
        m.light(SITE.at(u, v), height(ramp, v) + 2.9, 45_000.0, 13.0);
    }
    m.light(SITE.at(19.0, 8.0), SECOND + 3.0, 45_000.0, 14.0);
    m.light(SITE.at(28.0, 18.4), -2.6, 45_000.0, 13.0);
    m.light(SITE.at(19.0, 57.0), NORTHS[1] + 2.9, 45_000.0, 14.0);
}

pub fn draw(s: &mut Scene) {
    for car in &CARS {
        let (base, up) = under(car);
        s.car_on(base, up, car.3);
    }
    let white = M(Mat::WhitePaint);
    // Stalls along both sides of every ramp, and on the level top over the shops.
    let mut line = |[u0, u1]: [f32; 2], v: f32, y: [f32; 2]| {
        let y = y.map(|y| y + 0.02);
        SITE.slope(
            s,
            [white; 2],
            &[
                [u0, y[0], v - 0.05],
                [u1, y[0], v - 0.05],
                [u1, y[1], v + 0.05],
                [u0, y[1], v + 0.05],
            ],
        );
    };
    for (i, &(east, from, ..)) in RAMPS.iter().enumerate() {
        let sides = if east {
            [[20.7, 25.6], [33.3, 38.2]]
        } else {
            [[0.4, 5.3], [15.3, 20.2]]
        };
        for k in 0..12 {
            let v = from + 1.6 + 2.75 * k as f32;
            if v < TURN - 0.5 {
                for side in sides {
                    // The lowest ramp lies a little over its height.
                    let over = if RAMPS[i].2 == FLOOR { 0.02 } else { 0.0 };
                    line(side, v, [height(i, v - 0.05) + over, height(i, v + 0.05) + over]);
                }
            }
        }
    }
    for k in 0..13 {
        let u = 1.8 + 2.75 * k as f32;
        if u < TOWER[0] + 1.5 {
            for y in [TOP, SECOND] {
                SITE.cuboid(s, white, [u - 0.05, u + 0.05], [y - 0.01, y + 0.018], [0.4, 5.3]);
            }
        }
    }
    // Twin lamps on poles, on the wall down the middle.
    for v in [15.9, 33.0, 49.6] {
        let y = height(0, v) + 0.9;
        SITE.cuboid(s, C(0x3b4046), [20.37, 20.53], [y, y + 6.5], [v - 0.08, v + 0.08]);
        SITE.cuboid(s, C(0x3b4046), [18.9, 22.0], [y + 6.4, y + 6.5], [v - 0.04, v + 0.04]);
        for u in [18.7, 22.2] {
            SITE.cuboid(
                s,
                C(0x3b4046),
                [u - 0.4, u + 0.4],
                [y + 6.4, y + 6.55],
                [v - 0.2, v + 0.2],
            );
            SITE.cuboid(
                s,
                M(Mat::LampPale),
                [u - 0.35, u + 0.35],
                [y + 6.37, y + 6.4],
                [v - 0.15, v + 0.15],
            );
        }
    }
    // The tower's doors, one on each level.
    let f = SITE.left(TOWER[0]);
    for y in [TOP, SECOND] {
        slab(s, C(0x4c5156), f, [-12.75, -11.75], [y, y + 2.1], [0.0, 0.05]);
        slab(s, C(0x2b333b), f, [-12.05, -11.9], [y + 1.1, y + 1.8], [0.05, 0.06]);
    }
    let f = SITE.right(EAST);
    slab(s, C(0x4c5156), f, [11.6, 12.6], [-5.2, -3.0], [0.02, 0.07]);
    // A sign over the way in.
    slab(s, C(0x25507a), f, [16.6, 20.2], [-2.0, -1.4], [0.0, 0.08]);
    s.letters(Mat::Trim, "PARKING", f.p(18.4, -1.55, 0.09), f.right, f.out, 0.05);
    slab(s, M(Mat::YellowPaint), f, [15.95, 21.2], [-2.62, -2.52], [-0.28, 0.03]);
}
