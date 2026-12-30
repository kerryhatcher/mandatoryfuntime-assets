//! What stands in the big rooms: the seats of the arena with its floor, balcony, trusses and screens, the courts of the gym under
//! their track, and the pool.

use super::*;

/// The middle of the floor of the arena, and half the size of a court.
const MIDDLE: [f32; 2] = [142.6, 65.6];
const HALF: [f32; 2] = [7.62, 14.33];
/// The rows on the two long sides and at the western end: how many, how deep and how high each.
const ROWS: usize = 17;
const DEEP: f32 = 0.853;
const RISE: f32 = 6.1 / 17.5;
/// Where the first row starts, from the middle of the floor.
const NEAR: f32 = 10.8;
const WEST: f32 = 47.0;
/// Those of the low stand at the eastern end.
const FEW: usize = 9;
const FEW_RISE: f32 = 0.3;
const EAST: f32 = 84.25;
/// Seats along a row, between the flights.
const LONG: [[f32; 2]; 4] = [[34.3, 44.8], [46.4, 57.0], [58.6, 69.2], [70.8, 82.3]];
const ENDS: [[f32; 2]; 2] = [[136.4, 141.8], [143.4, 148.8]];
const LAST: [[f32; 2]; 2] = [[131.4, 141.8], [143.4, 153.8]];
const BALCONY: f32 = 3.5;
/// Rails on the main floor: behind the last rows, with ways to the flights between the seats, and round the track.
const RAILS: [[[f32; 2]; 2]; 18] = [
    [[117.2, 34.3], [117.2, 44.8]],
    [[117.2, 46.4], [117.2, 57.0]],
    [[117.2, 58.6], [117.2, 69.2]],
    [[117.2, 70.8], [117.2, 82.3]],
    [[117.2, 83.9], [117.2, 91.8]],
    [[168.0, 34.3], [168.0, 44.8]],
    [[168.0, 46.4], [168.0, 57.0]],
    [[168.0, 58.6], [168.0, 69.2]],
    [[168.0, 70.8], [168.0, 82.3]],
    [[168.0, 83.9], [168.0, 91.8]],
    [[117.2, 32.4], [135.0, 32.4]],
    [[136.4, 32.4], [141.8, 32.4]],
    [[143.4, 32.4], [148.8, 32.4]],
    [[150.2, 32.4], [168.0, 32.4]],
    [[-2.0, 41.4], [54.0, 41.4]],
    [[54.0, 41.4], [54.0, 69.0]],
    [[54.0, 69.0], [-2.0, 69.0]],
    [[-2.0, 69.0], [-2.0, 41.4]],
];
const MAPLE: Ink = C(0xd8b67c);

/// A row: where it lies, its floor, the side of its chairs' backs (0 to 3 as for furniture), and its blocks of seats.
struct Row {
    plan: [f32; 4],
    y: f32,
    back: usize,
    seats: &'static [[f32; 2]],
}

fn rows() -> Vec<Row> {
    let mut all = Vec::new();
    for k in 0..ROWS {
        let (near, far, y) = (DEEP * k as f32, DEEP * (k + 1) as f32, LOW + RISE * (k + 1) as f32);
        let end = if k + 1 == ROWS { 0.0 } else { 0.03 };
        all.push(Row {
            plan: [MIDDLE[0] - NEAR - far - end, 32.57, MIDDLE[0] - NEAR - near, 84.0],
            y,
            back: 1,
            seats: &LONG,
        });
        all.push(Row {
            plan: [MIDDLE[0] + NEAR + near, 32.57, MIDDLE[0] + NEAR + far + end, 84.0],
            y,
            back: 3,
            seats: &LONG,
        });
        all.push(Row {
            plan: [135.0, WEST - far - end, 150.2, WEST - near],
            y,
            back: 2,
            seats: &ENDS,
        });
    }
    for k in 0..FEW {
        let v = EAST + DEEP * k as f32;
        all.push(Row {
            plan: [130.0, v, 155.2, v + DEEP + if k + 1 == FEW { 0.0 } else { 0.03 }],
            y: LOW + FEW_RISE * (k + 1) as f32,
            back: 0,
            seats: &LAST,
        });
    }
    all
}

/// The strip of a row where the backs of its chairs are: a line at so much from its far edge, from and to along the row.
fn line(row: &Row, by: f32, [a, b]: [f32; 2]) -> [[f32; 2]; 2] {
    let [u0, v0, u1, v1] = row.plan;
    match row.back {
        1 => [[u0 + by, a], [u0 + by, b]],
        3 => [[u1 - by, a], [u1 - by, b]],
        2 => [[a, v0 + by], [b, v0 + by]],
        _ => [[a, v1 - by], [b, v1 - by]],
    }
}

pub fn build(m: &mut Model) {
    for row in rows() {
        let low = row.back == 0;
        m.floor(
            plan(row.plan),
            MAIN + row.y,
            if low { 0.31 } else { 0.36 },
            Mat::Concrete,
            Mat::PaintGrey,
        );
        for &block in row.seats {
            let [a, b] = line(&row, 0.07, block);
            m.edge(
                at(a[0], a[1]),
                at(b[0], b[1]),
                0.06,
                MAIN + row.y + 0.3,
                MAIN + row.y + 0.84,
            );
        }
        // Walls at the ends of the rows go up with them.
        let [u0, v0, u1, v1] = row.plan;
        let ends = match row.back {
            1 | 3 => vec![[u0, 84.0, u1, 84.14]],
            2 => vec![[134.88, v0, 135.02, v1], [150.18, v0, 150.32, v1]],
            _ => vec![[129.9, v0, 130.02, v1], [155.18, v0, 155.3, v1]],
        };
        for end in ends {
            m.solid(
                if low { Mat::PaintGrey } else { Mat::Putty },
                plan(end),
                MAIN + LOW,
                MAIN + row.y + 0.92,
            );
        }
    }
    for [a, b] in RAILS {
        m.edge(at(a[0], a[1]), at(b[0], b[1]), 0.08, MAIN - 0.3, MAIN + 1.08);
    }
    // The table of the scorers, the chairs of the teams, and the feet of both baskets.
    m.solid(
        Mat::Charcoal,
        plan([133.2, 57.6, 133.95, 73.6]),
        MAIN + LOW,
        MAIN + LOW + 0.8,
    );
    for [a, b] in [[51.4, 62.0], [69.4, 79.8]] {
        m.edge(at(151.75, a), at(151.75, b), 0.4, MAIN + LOW, MAIN + LOW + 0.86);
    }
    for side in [-1.0, 1.0] {
        let v = MIDDLE[1] + side * (HALF[1] + 1.75);
        m.solid(
            Mat::Charcoal,
            plan([MIDDLE[0] - 0.45, v - 0.6, MIDDLE[0] + 0.45, v + 0.6]),
            MAIN + LOW,
            MAIN + LOW + 1.3,
        );
        // The arm to the board starts low.
        m.edge(
            at(MIDDLE[0], v),
            at(MIDDLE[0], v - side * 1.8),
            0.3,
            MAIN + LOW + 1.0,
            MAIN + LOW + 2.6,
        );
    }
    // The balcony on its pillars, with a flight up at its eastern end.
    m.floor(
        plan([111.1, 33.0, 116.4, 84.0]),
        MAIN + BALCONY,
        0.4,
        Mat::Concrete,
        Mat::Putty,
    );
    for v in [34.4, 46.6, 57.8, 69.9, 82.8] {
        m.solid(
            Mat::Putty,
            plan([115.7, v - 0.3, 116.3, v + 0.3]),
            MAIN,
            MAIN + BALCONY - 0.4,
        );
    }
    let floor = MAIN + BALCONY;
    m.edge(at(116.3, 33.0), at(116.3, 84.0), 0.1, floor - 0.38, floor + 1.05);
    m.edge(at(111.1, 33.06), at(116.35, 33.06), 0.1, floor - 0.38, floor + 1.05);
    m.edge(at(112.86, 83.94), at(116.35, 83.94), 0.1, floor - 0.38, floor + 1.05);
    outdoors::steps(m, at(112.0, 90.4), at(112.0, 83.97), 1.5, [MAIN, floor], Mat::Concrete);
    for i in 0..8 {
        let v = |i: usize| 90.4 - 6.4 * i as f32 / 8.0;
        m.solid(
            Mat::Putty,
            plan([112.76, v(i + 1), 112.9, v(i)]),
            MAIN,
            MAIN + BALCONY * (i + 1) as f32 / 8.0 + 0.9,
        );
    }
    // Nobody gets in under the flight.
    m.solid(
        Mat::Putty,
        plan([111.1, 84.1, 112.9, 84.24]),
        MAIN,
        MAIN + BALCONY - 0.5,
    );
    for (u, v) in [
        (130.0, 40.0),
        (155.2, 40.0),
        (130.0, 57.0),
        (155.2, 57.0),
        (130.0, 74.0),
        (155.2, 74.0),
        (142.6, 48.0),
        (142.6, 84.0),
    ] {
        m.light(at(u, v), MAIN + 6.0, 220_000.0, 26.0);
    }
    // The posts under the track, and the blocks where swimmers start.
    for v in [41.1, 69.3] {
        for u in [-1.4, 12.4, 26.0, 39.6, 53.4] {
            m.solid(
                Mat::Putty,
                plan([u - 0.22, v - 0.22, u + 0.22, v + 0.22]),
                MAIN + LOW,
                MAIN - 0.4,
            );
        }
    }
    for i in 0..6 {
        let u = lane(i);
        m.solid(
            Mat::Trim,
            plan([u - 0.3, 39.2, u + 0.3, 39.9]),
            MAIN + LOW,
            MAIN + LOW + 0.65,
        );
    }
    for (u, v) in [(82.0, 46.0), (89.5, 46.0), (82.0, 58.0), (89.5, 58.0)] {
        m.light(at(u, v), MAIN + 4.0, 90_000.0, 14.0);
    }
}

/// The water of the pool, and the middle of each lane.
const WATER: [f32; 4] = [78.9, 40.4, 92.6, 63.3];
fn lane(i: usize) -> f32 {
    WATER[0] + (WATER[2] - WATER[0]) * (i as f32 + 0.5) / 6.0
}

/// Lines on a floor: a strip along the frame, and part of a circle.
fn strip(s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2]) {
    cuboid(s, paint, [u0, u1], [low, high], [v0, v1]);
}
fn curve(s: &mut Scene, paint: Ink, [u, v]: [f32; 2], r: f32, [from, to]: [f32; 2], y: f32) {
    let count = ((to - from).abs() * r / 0.5).ceil().max(6.0) as usize;
    let spot = |i: usize| {
        let a = from + (to - from) * i as f32 / count as f32;
        p3(u + r * a.cos(), y, v + r * a.sin())
    };
    for i in 0..count {
        let (a, b) = (spot(i), spot(i + 1));
        block(
            s,
            paint,
            (a + b) / 2.0,
            (b - a).normalize(),
            Vec3::new(a.distance(b) + 0.02, 0.006, 0.05),
        );
    }
}

/// The lines of a court for basketball, with its keys in a colour.
fn court(s: &mut Scene, lines: Ink, key: Ink, [u, v]: [f32; 2], [wide, long]: [f32; 2], y: f32) {
    use std::f32::consts::{FRAC_PI_2, PI, TAU};
    let l = [y + 0.012, y + 0.018];
    for side in [-1.0, 1.0] {
        let end = v + side * long;
        let foul = end - side * 5.79;
        strip(
            s,
            key,
            [u - 1.83, end.min(foul), u + 1.83, end.max(foul)],
            [y + 0.004, y + 0.01],
        );
        strip(s, lines, [u - wide, end - 0.03, u + wide, end + 0.03], l);
        strip(
            s,
            lines,
            [u + side * wide - 0.03, v - long, u + side * wide + 0.03, v + long],
            l,
        );
        strip(s, lines, [u - 1.83, foul - 0.03, u + 1.83, foul + 0.03], l);
        for k in [-1.83, 1.83] {
            strip(s, lines, [u + k - 0.03, end.min(foul), u + k + 0.03, end.max(foul)], l);
        }
        let toward = if side > 0.0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        curve(
            s,
            lines,
            [u, foul],
            1.83,
            [toward - FRAC_PI_2, toward + FRAC_PI_2],
            y + 0.022,
        );
        let reach = 6.6_f32.min(wide - 0.4);
        curve(
            s,
            lines,
            [u, end - side * 1.6],
            reach,
            [toward - FRAC_PI_2, toward + PI / 2.0],
            y + 0.022,
        );
        for k in [-reach, reach] {
            let from = end - side * 1.6;
            strip(
                s,
                lines,
                [u + k - 0.025, end.min(from), u + k + 0.025, end.max(from)],
                l,
            );
        }
    }
    strip(s, lines, [u - wide, v - 0.03, u + wide, v + 0.03], l);
    curve(s, lines, [u, v], 1.83, [0.0, TAU], y + 0.022);
}

/// A board with its hoop, over a floor. `side` tells which way the players come from.
fn basket(s: &mut Scene, [u, v]: [f32; 2], side: f32, y: f32) {
    cuboid(
        s,
        C(0xe9edee),
        [u - 0.915, u + 0.915],
        [y + 2.9, y + 3.97],
        [v - 0.02, v + 0.02],
    );
    cuboid(
        s,
        TEAM_WHITE,
        [u - 0.3, u + 0.3],
        [y + 3.08, y + 3.12],
        [v - side * 0.03 - 0.01, v - side * 0.03 + 0.01],
    );
    let spot = |i: usize| {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        p3(u + 0.23 * a.cos(), y + 3.05, v - side * 0.38 + 0.23 * a.sin())
    };
    for i in 0..12 {
        beam(s, TEAM_WHITE, spot(i), spot(i + 1), 0.025, 0.025);
        let low = |i: usize| spot(i).lerp(p3(u, y + 2.6, v - side * 0.38), 0.4) - Vec3::Y * 0.27;
        beam(s, M(Mat::Trim), spot(i), low(i + 1), 0.012, 0.012);
    }
}

fn chairs(s: &mut Scene, row: &Row) {
    for &[a, b] in row.seats {
        let count = ((b - a) / 0.53) as usize;
        for i in 0..count {
            let mid = a + (b - a) * (i as f32 + 0.5) / count as f32;
            let [p, _] = line(row, 0.27, [mid, mid]);
            let [q, _] = line(row, 0.08, [mid, mid]);
            let aside = row.back == 1 || row.back == 3;
            let half = |long: f32, deep: f32| if aside { [deep, long] } else { [long, deep] };
            for ([u, v], [du, dv], [low, high]) in
                [(p, half(0.22, 0.2), [0.38, 0.44]), (q, half(0.22, 0.025), [0.44, 0.82])]
            {
                cuboid(
                    s,
                    TEAM_WHITE,
                    [u - du, u + du],
                    [row.y + low, row.y + high],
                    [v - dv, v + dv],
                );
            }
        }
    }
}

/// A rail of three bars on posts, from one place to another over a floor.
fn rail(s: &mut Scene, a: [f32; 2], b: [f32; 2], y: f32) {
    let (p, q) = (p3(a[0], y, a[1]), p3(b[0], y, b[1]));
    for up in [0.2, 0.62, 1.04] {
        beam(s, WHITE, p + Vec3::Y * up, q + Vec3::Y * up, 0.05, 0.05);
    }
    let count = (p.distance(q) / 1.6).ceil() as usize;
    for i in 0..=count {
        let foot = p.lerp(q, i as f32 / count as f32);
        beam(s, WHITE, foot, foot + Vec3::Y * 1.02, 0.05, 0.05);
    }
}

pub fn draw(s: &mut Scene) {
    for row in rows() {
        chairs(s, &row);
        // Half steps in the flights between the seats.
        if row.back != 0 && row.y + RISE < 0.0 {
            let [u0, v0, u1, v1] = row.plan;
            let y = [row.y - 0.02, row.y + RISE / 2.0];
            match row.back {
                1 => {
                    for v in [45.6, 57.8, 70.0] {
                        strip(s, M(Mat::Concrete), [u0 + 0.04, v - 0.55, u0 + 0.34, v + 0.55], y)
                    }
                }
                3 => {
                    for v in [45.6, 57.8, 70.0] {
                        strip(s, M(Mat::Concrete), [u1 - 0.34, v - 0.55, u1 - 0.04, v + 0.55], y)
                    }
                }
                _ => {
                    strip(s, M(Mat::Concrete), [142.05, v0 + 0.04, 143.15, v0 + 0.34], y);
                    debug_assert!(v1 > v0)
                }
            }
        }
    }
    for [a, b] in RAILS {
        rail(s, a, b, 0.0);
    }
    strip(s, MAPLE, [131.9, 47.1, 153.3, 84.2], [LOW - 0.01, LOW + 0.002]);
    strip(s, MAPLE, [-5.0, 38.2, 57.0, 72.2], [LOW - 0.01, LOW + 0.002]);
    floor_of_the_arena(s);
    balcony(s);
    ceiling(s);
    screens(s);
    gym(s);
    pool(s);
}

fn floor_of_the_arena(s: &mut Scene) {
    let ([u, v], [wide, long]) = (MIDDLE, HALF);
    for side in [-1.0, 1.0] {
        // A dark band behind each end with the name of the university, and narrow ones along the sides.
        let (a, b) = (v + side * (long + 0.05), v + side * (long + 1.05));
        strip(
            s,
            DARK,
            [u - wide - 1.0, a.min(b), u + wide + 1.0, a.max(b)],
            [LOW + 0.004, LOW + 0.01],
        );

        words(
            s,
            TEAM_WHITE,
            "MACON UNIVERSITY",
            p3(u, LOW + 0.01, (a + b) / 2.0),
            along() * -side,
            inward() * -side,
            0.11,
        );
        let (a, b) = (u + side * (wide + 0.05), u + side * (wide + 1.0));
        strip(
            s,
            DARK,
            [a.min(b), v - long - 0.05, a.max(b), v + long + 0.05],
            [LOW + 0.004, LOW + 0.01],
        );
        // The baskets: an arm from the foot behind the line.
        let board = v + side * (long - 1.22);
        basket(s, [u, board], side, LOW);
        beam(
            s,
            WHITE,
            p3(u, LOW + 1.2, v + side * (long + 1.7)),
            p3(u, LOW + 3.3, board + side * 0.05),
            0.18,
            0.18,
        );
    }
    court(s, DARK, C(0xe79a2e), MIDDLE, HALF, LOW);
    words(s, TEAM_WHITE, "M", p3(u, LOW + 0.03, v), inward(), -along(), 0.34);
    // The table's white front, and folding chairs of both teams.
    cuboid(s, WHITE, [133.95, 133.98], [LOW + 0.1, LOW + 0.74], [57.8, 73.4]);
    for i in 0..38 {
        let v = 51.8 + i as f32 * 0.75;
        if !(61.6..69.6).contains(&v) && v < 79.5 {
            cuboid(
                s,
                DARK,
                [151.55, 151.95],
                [LOW + 0.42, LOW + 0.46],
                [v - 0.21, v + 0.21],
            );
            cuboid(
                s,
                DARK,
                [151.93, 151.97],
                [LOW + 0.46, LOW + 0.84],
                [v - 0.21, v + 0.21],
            );
            for d in [-0.18, 0.18] {
                cuboid(
                    s,
                    M(Mat::Steel),
                    [151.58, 151.6],
                    [LOW, LOW + 0.42],
                    [v + d - 0.01, v + d + 0.01],
                );
                cuboid(
                    s,
                    M(Mat::Steel),
                    [151.9, 151.92],
                    [LOW, LOW + 0.42],
                    [v + d - 0.01, v + d + 0.01],
                );
            }
        }
    }
}

fn balcony(s: &mut Scene) {
    let y = BALCONY;
    rail(s, [116.3, 33.1], [116.3, 83.9], y);
    rail(s, [111.3, 33.08], [116.3, 33.08], y);
    rail(s, [112.9, 83.92], [116.3, 83.92], y);
    // The board along its edge, which glows.
    cuboid(s, DARK, [116.42, 116.54], [y - 0.62, y + 0.12], [33.0, 84.0]);
    for v in [42.0, 58.5, 75.0] {
        words(
            s,
            M(Mat::Charcoal),
            "MACON BASKETBALL",
            p3(116.56, y - 0.25, v),
            inward(),
            Vec3::Y,
            0.085,
        );
    }
    // Rooms with glass fronts behind it.
    for i in 0..6 {
        let v = 36.0 + i as f32 * 8.0;
        cuboid(s, DARK, [111.24, 111.28], [y + 0.85, y + 2.75], [v - 0.1, v + 6.1]);
        cuboid(s, M(Mat::Glass), [111.28, 111.3], [y + 0.95, y + 2.65], [v, v + 6.0]);
    }
}

fn ceiling(s: &mut Scene) {
    let [u0, _, u1, _] = arena::HALL;
    for i in 0..11 {
        let v = 29.0 + i as f32 * 6.0;
        beam(s, WHITE, p3(u0 + 0.3, 8.7, v), p3(u1 - 0.3, 8.7, v), 0.14, 0.2);
        beam(s, WHITE, p3(u0 + 0.3, 7.3, v), p3(u1 - 0.3, 7.3, v), 0.14, 0.2);
        for k in 0..20 {
            let u = |k: usize| u0 + 0.4 + (u1 - u0 - 0.8) * k as f32 / 20.0;
            let (a, b) = if k % 2 == 0 { (7.3, 8.7) } else { (8.7, 7.3) };
            beam(s, WHITE, p3(u(k), a, v), p3(u(k + 1), b, v), 0.07, 0.07);
        }
    }
    // Two walks under the trusses, with rails, spotlights and loudspeakers.
    for u in [129.4, 155.8] {
        cuboid(s, M(Mat::Steel), [u - 0.5, u + 0.5], [6.5, 6.56], [29.0, 89.0]);
        for side in [-0.5, 0.5] {
            rail(s, [u + side, 29.0], [u + side, 89.0], 6.56);
        }
        for i in 0..10 {
            let v = 32.0 + i as f32 * 6.0;
            cuboid(s, DARK, [u - 0.14, u + 0.14], [6.2, 6.5], [v - 0.14, v + 0.14]);
            cuboid(
                s,
                M(Mat::LitGlass),
                [u - 0.11, u + 0.11],
                [6.17, 6.2],
                [v - 0.11, v + 0.11],
            );
        }
    }
    for (u, v) in [(134.0, 50.0), (151.0, 50.0), (134.0, 81.0), (151.0, 81.0)] {
        cuboid(s, DARK, [u - 0.5, u + 0.5], [5.7, 7.2], [v - 0.35, v + 0.35]);
    }
    // Lamps like bells.
    for i in 0..6 {
        for u in [114.4, 122.0, 136.0, 149.2, 163.2, 170.8] {
            let v = 32.0 + i as f32 * 11.0;
            let p = at(u, v).into();
            drum(s, WHITE, p, (MAIN + 6.62, 0.34), (MAIN + 7.1, 0.12), 10, 0.0);
            drum(s, M(Mat::LitGlass), p, (MAIN + 6.57, 0.3), (MAIN + 6.61, 0.3), 10, 0.0);
        }
    }
    // A black curtain at the eastern end, and banners over it.
    cuboid(s, DARK, [127.0, 158.2], [-1.4, 3.0], [91.86, 91.9]);
    for i in 0..18 {
        let (u, plum) = (128.4 + i as f32 * 1.67, !(4..14).contains(&i));
        let paint = if plum {
            [M(Mat::Plum), M(Mat::Navy), M(Mat::Gold)][i % 3]
        } else if i % 2 == 0 {
            DARK
        } else {
            TEAM_WHITE
        };
        cuboid(s, paint, [u - 0.6, u + 0.6], [3.3, 5.2], [91.86, 91.89]);
        cuboid(
            s,
            if plum {
                WHITE
            } else if i % 2 == 0 {
                TEAM_WHITE
            } else {
                WHITE
            },
            [u - 0.4, u + 0.4],
            [4.7, 4.95],
            [91.84, 91.86],
        );
    }
}

/// The cube of screens over the middle, with a ring of small ones under it.
fn screens(s: &mut Scene) {
    let [u, v] = MIDDLE;
    cuboid(s, DARK, [u - 1.9, u + 1.9], [2.4, 4.9], [v - 1.9, v + 1.9]);
    cuboid(s, DARK, [u - 1.5, u + 1.5], [1.5, 2.15], [v - 1.5, v + 1.5]);
    for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        beam(
            s,
            M(Mat::Steel),
            p3(u + a * 1.4, 4.9, v + b * 1.4),
            p3(u + a * 1.4, 7.3, v + b * 1.4),
            0.05,
            0.05,
        );
        beam(
            s,
            M(Mat::Steel),
            p3(u + a * 1.2, 2.15, v + b * 1.2),
            p3(u + a * 1.2, 2.4, v + b * 1.2),
            0.06,
            0.06,
        );
    }
    for (out, right) in [
        (along(), inward()),
        (-along(), -inward()),
        (inward(), -along()),
        (-inward(), along()),
    ] {
        let face = p3(u, 0.0, v);
        let panel = |s: &mut Scene, paint: Ink, far: f32, half: f32, [low, high]: [f32; 2]| {
            block(
                s,
                paint,
                face + out * far + Vec3::Y * (low + high) / 2.0,
                right,
                Vec3::new(half * 2.0, high - low, 0.02),
            )
        };
        panel(s, C(0xb8431c), 1.91, 1.7, [2.5, 4.15]);
        panel(s, C(0x2c3a5e), 1.51, 1.4, [1.6, 2.05]);
        words(s, WHITE, "M", face + out * 1.93 + Vec3::Y * 3.32, right, Vec3::Y, 0.18);
        words(
            s,
            WHITE,
            "HAWKINS ARENA",
            face + out * 1.92 + Vec3::Y * 4.53,
            right,
            Vec3::Y,
            0.045,
        );

        words(
            s,
            M(Mat::Charcoal),
            "GO PANDAS",
            face + out * 1.53 + Vec3::Y * 1.83,
            right,
            Vec3::Y,
            0.045,
        );
    }
}

fn gym(s: &mut Scene) {
    for u in [5.4, 26.0, 46.6] {
        court(s, M(Mat::Trim), C(0xb5562a), [u, 55.2], [7.0, 12.8], LOW);
        for side in [-1.0, 1.0] {
            let v = 55.2 + side * 11.6;
            basket(s, [u, v], side, LOW);
            // An arm from under the track.
            for y in [3.1, 3.8] {
                beam(
                    s,
                    M(Mat::Steel),
                    p3(u, LOW + y, v + side * 0.03),
                    p3(u, LOW + y + 1.7, 55.2 + side * 13.9),
                    0.07,
                    0.07,
                );
            }
        }
    }
    // Lanes on the track.
    for by in [1.05, 2.1] {
        let [u0, v0, u1, v1] = [-1.9 - by, 41.5 - by, 53.9 + by, 68.9 + by];
        for v in [v0, v1] {
            strip(s, M(Mat::Trim), [u0, v - 0.025, u1, v + 0.025], [0.004, 0.01]);
        }
        for u in [u0, u1] {
            strip(
                s,
                M(Mat::Trim),
                [u - 0.025, v0 + 0.025, u + 0.025, v1 - 0.025],
                [0.004, 0.01],
            );
        }
    }
}

fn pool(s: &mut Scene) {
    let [u0, v0, u1, v1] = WATER;
    strip(
        s,
        M(Mat::Trim),
        [u0 - 0.35, v0 - 0.35, u1 + 0.35, v1 + 0.35],
        [LOW + 0.003, LOW + 0.03],
    );
    strip(s, M(Mat::Water), WATER, [LOW + 0.03, LOW + 0.036]);
    for i in 0..6 {
        strip(
            s,
            M(Mat::Navy),
            [lane(i) - 0.12, v0 + 1.6, lane(i) + 0.12, v1 - 1.6],
            [LOW + 0.037, LOW + 0.041],
        );
        if i > 0 {
            // Floats between the lanes.
            let u = (lane(i) + lane(i - 1)) / 2.0;
            for k in 0..46 {
                let v = v0 + 0.1 + k as f32 * 0.5;
                strip(
                    s,
                    if k % 4 < 2 { TEAM_WHITE } else { WHITE },
                    [u - 0.05, v, u + 0.05, v + 0.42],
                    [LOW + 0.036, LOW + 0.1],
                );
            }
        }
    }
    for (u, v) in [(82.0, 46.0), (89.5, 46.0), (82.0, 58.0), (89.5, 58.0)] {
        cuboid(s, M(Mat::LitGlass), [u - 0.6, u + 0.6], [4.8, 4.86], [v - 1.2, v + 1.2]);
    }
}
