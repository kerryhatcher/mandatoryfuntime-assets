//! Both stands. Their rows bend round the field: along the stand they come nearer to it by `a * a / BEND`. `q` is how far a row is
//! from the middle of the field at the middle of the stand.

use super::*;

const BEND: f32 = 596.0;
/// The main stand, with its back to University Center Drive, and the low one with the press box.
const MAIN: f32 = -1.0;
const LOW: f32 = 1.0;
/// Where the aisles are at the front of the lower rows, and the ends of these.
const LOWER: [f32; 9] = [-46.8, -36.5, -24.8, -12.6, 0.0, 12.6, 24.8, 36.5, 46.8];
const UPPER: [f32; 7] = [-35.3, -25.3, -12.8, 0.0, 12.8, 25.3, 35.3];
const HALF: f32 = 35.3;
/// Half the width of a passage through the upper rows, and of a flight up to them.
const PASSAGE: f32 = 1.55;
const FLIGHT: f32 = 0.75;
/// The upper rows: where the first starts, how deep and high each is, and its height over the turf.
const FIRST: f32 = 51.6;
const DEEP: f32 = 0.8;
const RISE: f32 = 0.345;
const BASE: f32 = 6.37;
const COUNT: usize = 26;
/// The rows that the passages and flights cut through.
const CUT: usize = 4;
/// Where the brick wall under the upper rows is.
const UNDER: f32 = 57.2;
const SEAT: Ink = C(0xaeb4b8);

const TEAM_WHITE: Ink = C(0xf5f5ef);
const BRICK: Mat = Mat::RedBrick;
const CAP: Mat = Mat::Stone;

struct Row {
    side: f32,
    span: [f32; 2],
    q: [f32; 2],
    high: f32,
    seats: Seats,
}
#[derive(Clone, Copy, PartialEq)]
enum Seats {
    None,
    Bench,
    Chairs,
    /// Short benches with places for wheelchairs between them.
    Few,
}

pub fn spot(side: f32, a: f32, q: f32) -> Vec2 {
    at(a, across(side, a, q))
}
fn across(side: f32, a: f32, q: f32) -> f32 {
    side * (q - a * a / BEND)
}
/// How much wider the lower rows get to the back.
fn fan(q: f32) -> f32 {
    1.0 + 0.0075 * (q - 38.9)
}
fn fan_up(q: f32) -> f32 {
    1.0 + 0.0031 * (q - 54.8).max(0.0)
}

fn rows() -> Vec<Row> {
    let mut all = Vec::new();
    for side in [MAIN, LOW] {
        // The walk along the front wall, and the rows from there.
        let (front, start, deep, base, rise, count) = if side == MAIN {
            (38.95, 40.3, 0.8, 1.757, 0.257, 10)
        } else {
            (38.75, 39.6, 0.79, 1.785, 0.2555, 11)
        };
        for (i, w) in LOWER.windows(2).enumerate() {
            let places = side == LOW && i % 2 == 0;
            let mut add = |q: [f32; 2], high: f32, seats: Seats| {
                all.push(Row {
                    side,
                    span: [w[0] * fan(q[0]), w[1] * fan(q[0])],
                    q,
                    high,
                    seats,
                })
            };
            add([front, start], base - rise, Seats::None);
            for k in 0..count {
                let q = start + deep * k as f32;
                if places && k == count - 1 {
                    add([q, q + deep], LEVEL, Seats::Few);
                } else {
                    add([q, q + deep], base + rise * k as f32, Seats::Bench);
                }
            }
        }
    }
    for k in 0..COUNT {
        let q = FIRST + DEEP * k as f32;
        let mut cuts = Vec::new();
        for w in UPPER.windows(2) {
            let edge = |a: f32| {
                if a.abs() > 35.0 {
                    0.0
                } else if (a.abs() - 12.8).abs() < 0.1 {
                    PASSAGE
                } else {
                    FLIGHT
                }
            };
            cuts.push(if k < CUT {
                [w[0] + edge(w[0]), w[1] - edge(w[1])]
            } else {
                [w[0] * fan_up(q), w[1] * fan_up(q)]
            });
        }
        for (i, span) in cuts.into_iter().enumerate() {
            let seats = if k < CUT + 1 && (1..5).contains(&i) {
                Seats::Chairs
            } else {
                Seats::Bench
            };
            all.push(Row {
                side: MAIN,
                span,
                q: [q, q + DEEP],
                high: BASE + RISE * k as f32,
                seats,
            });
        }
    }
    all
}

/// How far from the end of its row the first chair is: a way stays free there, wider in the row where the flights end.
fn beside(row: &Row) -> f32 {
    if row.q[0] > FIRST + DEEP * (CUT as f32 - 0.5) {
        2.3
    } else {
        1.3
    }
}

/// A strip of a stand, from one place along it to another and from row line to row line.
fn strip(side: f32, [a, b]: [f32; 2], [near, far]: [f32; 2]) -> Vec<[f32; 2]> {
    wound(
        [(a, near), (b, near), (b, far), (a, far)]
            .map(|(a, q)| spot(side, a, q).into())
            .to_vec(),
    )
}

/// A wall along a row line, from one place to another.
fn along(m: &mut Model, mat: Mat, side: f32, [a, b]: [f32; 2], q: [f32; 2], [low, high]: [f32; 2]) {
    let count = ((b - a) / 7.0).ceil() as usize;
    for i in 0..count {
        let step = |i: usize| a + (b - a) * i as f32 / count as f32;
        m.solid(mat, strip(side, [step(i), step(i + 1)], q), FIELD + low, FIELD + high);
    }
}

pub fn build(m: &mut Model) {
    for row in rows() {
        let [a, b] = row.span;
        // Each goes a little under the next, so that nobody falls between them.
        // Rows between walls end just short of them.
        let over = if row.side == MAIN && row.q[0] > 50.0 && row.q[0] < FIRST + DEEP * (CUT as f32 - 0.5) {
            -0.005
        } else {
            0.02
        };
        m.floor(
            strip(row.side, [a - over, b + over], [row.q[0], row.q[1] + 0.03]),
            FIELD + row.high,
            0.16,
            Mat::Concrete,
            Mat::PaintGrey,
        );
        if row.seats == Seats::Chairs {
            // Nobody walks through the backs of the chairs.
            let free = beside(&row);
            for i in 0..2 {
                let step = |i: usize| a + free + (b - a - 2.0 * free) * i as f32 / 2.0;
                m.edge(
                    spot(row.side, step(i), row.q[1] - 0.02),
                    spot(row.side, step(i + 1), row.q[1] - 0.02),
                    0.06,
                    FIELD + row.high + 0.3,
                    FIELD + row.high + 0.84,
                );
            }
        }
    }
    for side in [MAIN, LOW] {
        // The slab behind the lower rows, which goes over onto the ground of the level.
        let far = if side == MAIN { UNDER + 0.4 } else { 53.6 };
        for w in LOWER.windows(2) {
            m.floor(
                strip(side, [w[0] * fan(48.3) - 0.02, w[1] * fan(48.3) + 0.02], [48.27, far]),
                FIELD + LEVEL + 0.004,
                0.3,
                Mat::Concrete,
                Mat::Concrete,
            );
        }
        // Nobody gets in under it at the ends.
        for a in [-46.8, 46.8] {
            m.edge(
                spot(side, a * fan(48.3), 48.2),
                spot(side, a * fan(48.3), far),
                0.16,
                FIELD - 0.5,
                FIELD + LEVEL - 0.25,
            );
        }
        lower_walls(m, side);
    }
    upper(m);
}

/// The brick walls round the lower rows, with their caps, and two flights down to the field.
fn lower_walls(m: &mut Model, side: f32) {
    let front = if side == MAIN { 38.95 } else { 38.75 };
    let gates = [[-25.2, -24.0], [24.0, 25.2]];
    for [a, b] in [[-46.9, gates[0][0]], [gates[0][1], gates[1][0]], [gates[1][1], 46.9]] {
        along(m, BRICK, side, [a, b], [front - 0.3, front + 0.02], [-0.5, 2.25]);
        along(m, CAP, side, [a, b], [front - 0.36, front + 0.06], [2.25, 2.38]);
    }
    let first = if side == MAIN { 1.5 } else { 1.53 };
    for s in [-1.0, 1.0] {
        let walk = |a: f32, q: f32| spot(side, a * s, q);
        let turned = |a: f32, b: f32| if s < 0.0 { [-b, -a] } else { [a, b] };
        m.floor(
            strip(side, turned(23.95, 25.25), [front - 1.6, front + 0.05]),
            FIELD + first,
            0.2,
            Mat::Concrete,
            Mat::Concrete,
        );
        outdoors::steps(
            m,
            walk(28.4, front - 0.95),
            walk(25.2, front - 0.95),
            1.24,
            [FIELD - 0.02, FIELD + first],
            Mat::Concrete,
        );
        along(
            m,
            BRICK,
            side,
            turned(23.7, 28.5),
            [front - 1.9, front - 1.6],
            [-0.5, 1.0],
        );
        along(
            m,
            BRICK,
            side,
            turned(23.7, 26.8),
            [front - 1.9, front - 1.6],
            [1.0, 2.38],
        );
        along(
            m,
            BRICK,
            side,
            turned(23.7, 23.95),
            [front - 1.6, front - 0.3],
            [-0.5, 2.36],
        );
        // The ends of the stand go up with the rows.
        let mut q = front - 0.3;
        for i in 0..6 {
            let next = if i == 5 { 48.4 } else { q + 1.65 };
            let high = first + (next - front - 0.3) * 0.318 + 0.75;
            let end = |q: f32| spot(side, s * (47.0 * fan(q)), q);
            m.solid(BRICK, Model::band(end(q), end(next), 0.3), FIELD - 0.5, FIELD + high);
            m.solid(
                CAP,
                Model::band(end(q), end(next), 0.42),
                FIELD + high,
                FIELD + high + 0.12,
            );
            q = next;
        }
    }
}

fn upper(m: &mut Model) {
    let line = |k: usize| FIRST + DEEP * k as f32;
    let deck = |q: f32| BASE + RISE * ((q - FIRST) / DEEP).floor();
    // The front wall, and beside each passage and flight a wall that goes up with the rows.
    let holes = [-25.3, -12.8, 0.0, 12.8, 25.3];
    let half = |i: usize| if i % 2 == 1 { PASSAGE } else { FLIGHT };
    let mut from = -HALF;
    for (i, a) in holes.into_iter().chain([HALF]).enumerate() {
        let to = if i == 5 { HALF } else { a - half(i) };
        along(
            m,
            BRICK,
            MAIN,
            [from, to],
            [FIRST - 0.27, FIRST + 0.02],
            [LEVEL - 0.3, 7.3],
        );
        along(m, CAP, MAIN, [from, to], [FIRST - 0.32, FIRST + 0.05], [7.3, 7.42]);
        from = if i == 5 { HALF } else { a + half(i) };
    }
    for (i, a) in holes.into_iter().enumerate() {
        let last = line(CUT);
        for s in [-1.0, 1.0] {
            let edge = a + s * (half(i) + 0.08);
            for k in 0..CUT {
                m.solid(
                    BRICK,
                    Model::band(spot(MAIN, edge, line(k)), spot(MAIN, edge, line(k + 1)), 0.2),
                    FIELD + LEVEL - 0.3,
                    FIELD + deck(line(k) + 0.1) + 1.0,
                );
            }
            if i % 2 == 1 {
                // The wall of the passage, up to the rows over it.
                m.solid(
                    BRICK,
                    Model::band(spot(MAIN, edge, last), spot(MAIN, edge, UNDER + 0.3), 0.2),
                    FIELD + LEVEL - 0.3,
                    FIELD + deck(last + 0.1) - 0.17,
                );
            }
        }
        if i % 2 == 1 {
            along(
                m,
                BRICK,
                MAIN,
                [a - PASSAGE, a + PASSAGE],
                [last - 0.02, last + 0.16],
                [deck(last + 0.1) - 0.3, deck(last + 0.1) + 1.0],
            );
        } else {
            outdoors::steps(
                m,
                spot(MAIN, a, 50.6),
                spot(MAIN, a, last + 0.02),
                FLIGHT * 2.0 - 0.04,
                [FIELD + LEVEL + 0.004, FIELD + deck(last + 0.1)],
                Mat::Concrete,
            );
        }
    }
    // Under the rows a brick wall, open where the passages are.
    let mut from = -HALF;
    for a in [-12.8, 12.8, HALF + 1.6] {
        let to = if a > 30.0 { HALF } else { a - PASSAGE - 0.1 };
        along(
            m,
            BRICK,
            MAIN,
            [from, to],
            [UNDER, UNDER + 0.3],
            [LEVEL - 0.3, deck(UNDER) - 0.17],
        );
        from = a + PASSAGE + 0.1;
    }
    // Both ends: a brick wall up to the front of the rows, then steel. Nobody falls off.
    for s in [-1.0, 1.0] {
        let edge = |q: f32| spot(MAIN, s * (HALF * fan_up(q) + 0.12), q);
        for k in 0..COUNT {
            let (a, b, y) = (edge(line(k)), edge(line(k + 1)), deck(line(k) + 0.1));
            if line(k) < UNDER {
                m.solid(BRICK, Model::band(a, b, 0.2), FIELD + LEVEL - 0.3, FIELD + y - 0.02);
            }
            m.edge(a, b, 0.12, FIELD + y - 0.3, FIELD + y + 1.05);
        }
    }
    // The screen behind the last row.
    let back = line(COUNT);
    let count = 10;
    for i in 0..count {
        let a = |i: usize| (-1.0 + 2.0 * i as f32 / count as f32) * HALF * fan_up(back);
        m.edge(
            spot(MAIN, a(i), back + 0.06),
            spot(MAIN, a(i + 1), back + 0.06),
            0.14,
            FIELD + 14.0,
            FIELD + 16.4,
        );
    }
    for a in posts() {
        for q in [64.0, 71.6] {
            let p = spot(MAIN, a, q);
            m.solid(
                Mat::PaintGrey,
                Model::band(p - ACROSS * 0.16, p + ACROSS * 0.16, 0.3),
                FIELD + LEVEL - 0.3,
                FIELD + BASE + (q - FIRST) * RISE / DEEP - 0.75,
            );
        }
    }
}

/// Where the frames under the upper rows stand.
fn posts() -> impl Iterator<Item = f32> {
    (0..13).map(|i| (i as f32 - 6.0) * 6.1)
}

pub fn draw(s: &mut Scene) {
    for row in rows() {
        let [a, b] = row.span;
        let q = row.q[1] - 0.17;
        // Rows that end at an aisle keep it free.
        let free = |a: f32| {
            if LOWER.iter().chain(&UPPER).any(|e| {
                (e.abs() - 46.8).abs() > 0.1 && (e.abs() - 35.3).abs() > 0.1 && (a.abs() - e.abs()).abs() < 2.5
            }) {
                0.62
            } else {
                0.25
            }
        };
        let (a, b) = if row.q[0] < FIRST + DEEP * CUT as f32 && row.q[0] > 50.0 {
            (a + 0.25, b - 0.25)
        } else {
            (a + free(a), b - free(b))
        };
        match row.seats {
            Seats::None => {}
            Seats::Bench => {
                for i in 0..2 {
                    let (from, to) = (a + (b - a) * i as f32 / 2.0, a + (b - a) * (i + 1) as f32 / 2.0);
                    plank(
                        s,
                        SEAT,
                        row.side,
                        [from, to],
                        q,
                        [row.high + 0.4, row.high + 0.45],
                        0.28,
                    );
                    for a in [from + 0.8, (from + to) / 2.0, to - 0.8] {
                        plank(
                            s,
                            M(Mat::Steel),
                            row.side,
                            [a - 0.03, a + 0.03],
                            q,
                            [row.high, row.high + 0.4],
                            0.2,
                        );
                    }
                }
            }
            Seats::Chairs => {
                // Beside the flights and passages a way stays free from row to row.
                let (a, b) = (a + beside(&row) - 0.25, b - beside(&row) + 0.25);
                let count = ((b - a) / 0.52) as usize;
                for i in 0..count {
                    let a = a + (b - a) * (i as f32 + 0.5) / count as f32;
                    plank(
                        s,
                        TEAM_WHITE,
                        row.side,
                        [a - 0.21, a + 0.21],
                        q,
                        [row.high + 0.38, row.high + 0.44],
                        0.34,
                    );
                    plank(
                        s,
                        TEAM_WHITE,
                        row.side,
                        [a - 0.21, a + 0.21],
                        q + 0.15,
                        [row.high + 0.44, row.high + 0.82],
                        0.05,
                    );
                }
            }
            Seats::Few => {
                for i in 0..4 {
                    let a = a + (b - a) * (i as f32 + 0.5) / 4.0;
                    plank(
                        s,
                        SEAT,
                        row.side,
                        [a - 0.6, a + 0.6],
                        q,
                        [row.high + 0.4, row.high + 0.45],
                        0.28,
                    );
                    for a in [a - 0.4, a + 0.4] {
                        plank(
                            s,
                            M(Mat::Steel),
                            row.side,
                            [a - 0.03, a + 0.03],
                            q,
                            [row.high, row.high + 0.4],
                            0.2,
                        );
                    }
                }
            }
        }
    }
    steel(s);
    // Pennants behind the last row.
    for (a, colour) in (0..8).map(|i| {
        (
            -36.0 + i as f32 * 10.2,
            if i % 2 == 0 { TEAM_WHITE } else { M(Mat::Trim) },
        )
    }) {
        let p = spot(MAIN, a, FIRST + DEEP * COUNT as f32 + 0.06);
        drum(
            s,
            M(Mat::Trim),
            p.into(),
            (FIELD + 16.3, 0.03),
            (FIELD + 18.6, 0.03),
            6,
            0.0,
        );
        block(
            s,
            colour,
            Vec3::new(p.x, FIELD + 18.3, p.y) + way(ALONG) * 0.42,
            way(ALONG),
            Vec3::new(0.8, 0.5, 0.015),
        );
    }
}

/// A board along a row.
fn plank(s: &mut Scene, paint: Ink, side: f32, [a, b]: [f32; 2], q: f32, [low, high]: [f32; 2], wide: f32) {
    let (p, r) = (spot(side, a, q), spot(side, b, q));
    let middle = (p + r) / 2.0;
    block(
        s,
        paint,
        Vec3::new(middle.x, FIELD + (low + high) / 2.0, middle.y),
        way((r - p).normalize()),
        Vec3::new(p.distance(r), high - low, wide),
    );
}

/// The frames under the upper rows, the rails at their ends, and the screen at the back with its words.
fn steel(s: &mut Scene) {
    let slope = |q: f32| BASE + (q - FIRST) * RISE / DEEP;
    let up = |a: f32, q: f32, y: f32| {
        let p = spot(MAIN, a, q);
        Vec3::new(p.x, FIELD + y, p.y)
    };
    let grey = M(Mat::PaintGrey);
    let back = FIRST + DEEP * COUNT as f32;
    for a in posts() {
        beam(
            s,
            grey,
            up(a, UNDER + 0.3, slope(UNDER) - 0.72),
            up(a, back, slope(back) - 0.72),
            0.45,
            0.2,
        );
        beam(
            s,
            grey,
            up(a, 71.6, LEVEL + 5.5),
            up(a, 66.8, slope(66.8) - 0.9),
            0.15,
            0.15,
        );
    }
    for q in [60.5, 64.0, 68.0, 71.6] {
        for i in 0..12 {
            let a = |i: usize| (i as f32 - 6.0) * 6.1;
            beam(
                s,
                grey,
                up(a(i), q, slope(q) - 0.42),
                up(a(i + 1), q, slope(q) - 0.42),
                0.2,
                0.12,
            );
        }
    }
    for side in [-1.0, 1.0] {
        let end = |q: f32| side * (HALF * fan_up(q) + 0.12);
        for y in [0.15, 0.6, 1.05] {
            beam(
                s,
                M(Mat::Steel),
                up(end(FIRST), FIRST, slope(FIRST) + y),
                up(end(back), back, slope(back) + y),
                0.045,
                0.045,
            );
        }
        beam(
            s,
            grey,
            up(end(UNDER), UNDER, slope(UNDER) - 0.3),
            up(end(back), back, slope(back) - 0.3),
            0.6,
            0.08,
        );
        for k in 0..=13 {
            let q = FIRST + DEEP * 2.0 * k as f32;
            beam(
                s,
                M(Mat::Steel),
                up(end(q), q, slope(q) - 0.2),
                up(end(q), q, slope(q) + 1.05),
                0.05,
                0.05,
            );
        }
    }
    let wide = HALF * fan_up(back);
    for i in 0..12 {
        let a = |i: usize| (-1.0 + 2.0 * i as f32 / 12.0) * wide;
        let (p, r) = (spot(MAIN, a(i), back + 0.06), spot(MAIN, a(i + 1), back + 0.06));
        let (middle, long) = ((p + r) / 2.0, way((r - p).normalize()));
        // The mesh hangs lower at its middle.
        let low = 10.4 - 1.6 * (1.0 - (a(i) + a(i + 1)).abs() / (2.0 * wide));
        block(
            s,
            C(0x5d6a74),
            Vec3::new(middle.x, FIELD + (low + 16.3) / 2.0, middle.y),
            long,
            Vec3::new(p.distance(r) + 0.02, 16.3 - low, 0.06),
        );
        beam(
            s,
            grey,
            Vec3::new(p.x, FIELD + 16.35, p.y),
            Vec3::new(r.x, FIELD + 16.35, r.y),
            0.12,
            0.1,
        );
    }
    let q = back + 0.24;
    for i in 0..4 {
        let a = |i: usize| -13.0 + 6.5 * i as f32;
        plank(s, C(0x23282c), MAIN, [a(i), a(i + 1)], q, [13.9, 15.9], 0.2);
    }
    // The street is on this side: words run along the frame the other way.
    let mut word = |text: &str, middle: f32, paint: Ink, size: f32| {
        words(s, paint, text, up(middle, q + 0.14, 14.9), way(ALONG), Vec3::Y, size)
    };

    word("MACON", -7.6, M(Mat::Trim), 0.2);
    word("PANDAS", 7.4, M(Mat::Trim), 0.2);
    word("M", 0.0, TEAM_WHITE, 0.24);
}

/// Words of dots: their middle, the way they run, and up.
pub fn words(s: &mut Scene, paint: Ink, text: &str, middle: Vec3, right: Vec3, up: Vec3, dot: f32) {
    s.signage(|s| {
        let start = -(text.chars().count() as f32 * 6.0 - 1.0) / 2.0;
        ink(s, paint, |t| {
            for (i, c) in text.chars().enumerate() {
                for (row, [from, to]) in runs(c) {
                    let x = start + i as f32 * 6.0 + (from + to) as f32 / 2.0;
                    t.tilted_block(
                        middle + right * x * dot + up * (3.0 - row as f32) * dot,
                        right,
                        up,
                        Vec3::new((to - from) as f32 * dot, dot, 0.05),
                    );
                }
            }
        });
    });
}

/// The dots of a letter as bars: the row, and from and to in it.
pub fn runs(c: char) -> Vec<(usize, [usize; 2])> {
    let mut all = Vec::new();
    for (row, bits) in letter(c).into_iter().enumerate() {
        let mut from = None;
        for x in 0..=5 {
            let on = x < 5 && bits >> (4 - x) & 1 == 1;
            match (on, from) {
                (true, None) => from = Some(x),
                (false, Some(a)) => {
                    all.push((row, [a, x]));
                    from = None;
                }
                _ => {}
            }
        }
    }
    all
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all = Vec::new();
    for side in [MAIN, LOW] {
        all.extend(LOWER.windows(2).flat_map(|w| {
            [(38.7, 43.0, 2.8), (43.0, 48.3, LEVEL)]
                .map(|(near, far, y)| (strip(side, [w[0], w[1]].map(|a| a * fan(far)), [near, far]), FIELD + y))
        }));
    }
    all.extend(UPPER.windows(2).flat_map(|w| {
        [(51.3, 58.0, 9.0), (58.0, 65.0, 12.0), (65.0, 72.5, 15.2)].map(|(near, far, y)| {
            (
                strip(MAIN, [w[0], w[1]].map(|a| a * fan_up(far)), [near, far]),
                FIELD + y,
            )
        })
    }));
    all
}
