//! The seats round the plate: five rows behind a walk, in three straight pieces that meet at their corners, and the dugouts under
//! the outer half of each arm.

use super::*;

const BRICK: Mat = Mat::RedBrick;
const CAP: Mat = Mat::Stone;
const SEAT: Ink = C(0xaeb4b8);

const TEAM_WHITE: Ink = C(0xf5f5ef);
const STEEL: Ink = C(0x8f969a);
/// The walk along the front, how deep and high each row is, and how many there are.
const FIRST: f32 = 32.48;
const WALK: f32 = 0.95;
const DEEP: f32 = 0.9;
const RISE: f32 = 0.36;
const ROWS: usize = 5;
/// Where the lower two rows end and the dugouts start. Its floor, and where it ends.
const CUT: f32 = 13.0;
pub const PIT: f32 = 30.2;
pub const LAST: f32 = 30.6;
/// The aisles: beside the middle rows, and along the arms.
const AISLES: [f32; 3] = [-1.25, 11.3, 21.5];
const MIDDLE: f32 = 4.4;
const FREE: f32 = 0.6;

/// From and to of a row, counted from the front of the seats.
fn row(k: usize) -> [f32; 2] {
    if k == 0 {
        [0.0, WALK]
    } else {
        [WALK + DEEP * (k - 1) as f32, WALK + DEEP * k as f32]
    }
}
fn high(k: usize) -> f32 {
    FIRST + RISE * k as f32
}
/// The height of the seats so far behind their front.
pub fn height(d: f32) -> f32 {
    if d < WALK {
        FIRST
    } else {
        (FIRST + RISE * (((d - WALK) / DEEP).floor() + 1.0)).min(LEVEL)
    }
}
/// Where the arm meets the middle, so far behind the front.
fn corner(d: f32) -> f32 {
    -3.89 - 0.4142 * d
}
fn bend(s: f32, d: f32) -> Vec2 {
    arm(s, corner(d), SIDE + d)
}
/// The three pieces of a strip behind the front: from and to in depth, and where it ends on each arm.
fn round([d0, d1]: [f32; 2], stop: impl Fn(f32) -> f32) -> Vec<Vec<[f32; 2]>> {
    let side = |s: f32| {
        turned(vec![
            arm(s, corner(d0) - 0.03, SIDE + d0),
            arm(s, stop(s), SIDE + d0),
            arm(s, stop(s), SIDE + d1),
            arm(s, corner(d1) - 0.03, SIDE + d1),
        ])
    };
    vec![
        side(1.0),
        turned(vec![bend(-1.0, d0), bend(1.0, d0), bend(1.0, d1), bend(-1.0, d1)]),
        side(-1.0),
    ]
}
/// The front line of the seats from one arm to the other, so far behind it.
pub fn front(d: f32, stop: f32) -> [Vec2; 4] {
    [
        arm(-1.0, stop, SIDE + d),
        bend(-1.0, d),
        bend(1.0, d),
        arm(1.0, stop, SIDE + d),
    ]
}

pub fn build(m: &mut Model) {
    for k in 0..=ROWS {
        let [a, b] = row(k);

        for piece in round([a, b + 0.03], |s| if k < 2 { CUT } else { end_wall(s) }) {
            m.floor(piece, high(k), 0.16, Mat::Concrete, Mat::PaintGrey);
        }
    }
    // The wall before them, with its rail.
    for w in front(-0.12, CUT + 0.1).windows(2) {
        let long = (w[1] - w[0]).normalize() * 0.1;
        m.solid(BRICK, Model::band(w[0] - long, w[1] + long, 0.28), 30.4, FIRST - 0.02);
        m.solid(
            CAP,
            Model::band(w[0] - long, w[1] + long, 0.4),
            FIRST - 0.02,
            FIRST + 0.08,
        );
        m.edge(w[0], w[1], 0.12, FIRST - 0.1, FIRST + 1.05);
    }
    for s in [-1.0, 1.0] {
        dugout(m, s);
        // The end of the arm goes up with the rows.
        for k in 2..=ROWS {
            let [a, b] = row(k);

            let t = end_wall(s);
            m.solid(
                BRICK,
                Model::band(arm(s, t, SIDE + a), arm(s, t, SIDE + b), 0.3),
                30.3,
                high(k) + 0.5,
            );
            m.solid(
                CAP,
                Model::band(arm(s, t, SIDE + a), arm(s, t, SIDE + b), 0.4),
                high(k) + 0.5,
                high(k) + 0.6,
            );
            m.edge(arm(s, t, SIDE + a), arm(s, t, SIDE + b), 0.12, high(k), high(k) + 1.05);
        }
        // Nobody walks through the backs of the chairs.
        for k in 1..=ROWS {
            for [a, b] in chairs(s, k) {
                m.edge(a, b, 0.06, high(k) + 0.31, high(k) + 0.84);
            }
        }
    }
}

/// A sunken floor with a step along its front, under a roof that the rows make, with a bench along its back wall.
fn dugout(m: &mut Model, s: f32) {
    let band = |t: [f32; 2], w: f32, thick: f32| Model::band(arm(s, t[0], w), arm(s, t[1], w), thick);
    let across = |t: f32, w: [f32; 2], thick: f32| Model::band(arm(s, t, w[0]), arm(s, t, w[1]), thick);
    m.floor(
        strip(s, [CUT - 0.05, LAST + 0.05], [13.27, 17.56]),
        PIT,
        0.2,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        strip(s, [CUT - 0.05, LAST + 0.05], [12.42, 13.32]),
        PIT + 0.42,
        0.45,
        Mat::Concrete,
        Mat::Concrete,
    );
    for t in [CUT - 0.02, LAST + 0.15] {
        m.solid(BRICK, across(t, [12.1, 17.3], 0.26), 29.8, 33.0);
    }
    // The two lower rows end over the dugout at a wall.
    m.solid(BRICK, across(CUT - 0.02, [11.95, 13.8], 0.26), 33.0, high(1) + 0.98);
    m.solid(
        CAP,
        across(CUT - 0.02, [11.88, 13.8], 0.36),
        high(1) + 0.98,
        high(1) + 1.06,
    );
    m.solid(BRICK, band([LAST + 0.02, end(s)], 13.8, 0.26), 30.3, 33.0);
    // Behind the eastern one are the offices, with a door to it.
    m.solid(
        Mat::Concrete,
        band([CUT, if s > 0.0 { 22.3 } else { LAST + 0.2 }], 17.45, 0.24),
        29.8,
        34.3,
    );
    // The edge of its roof, with a rail for those who sit above.

    m.show(
        Mat::Charcoal,
        band([CUT + 0.12, end_wall(s)], 13.77, 0.14),
        32.72,
        high(2) + 0.3,
    );
    m.show(
        Mat::Charcoal,
        band([CUT + 0.12, end_wall(s)], 13.76, 0.19),
        32.82,
        32.94,
    );
    m.edge(arm(s, CUT, 13.77), arm(s, end(s), 13.77), 0.14, 32.72, high(2) + 1.05);
    m.show(Mat::Concrete, strip(s, [CUT + 0.12, LAST], [13.85, 17.3]), 32.86, 32.96);
    for t in [17.5, 25.9] {
        m.solid(BRICK, strip(s, [t - 0.2, t + 0.2], [13.85, 14.25]), PIT - 0.1, 32.86);
    }
    // The padded rail before it, in two pieces with ways up to the field between.
    for t in [[14.3, 20.5], [21.7, 29.3]] {
        m.solid(Mat::Concrete, band(t, 12.3, 0.24), 29.9, 31.02);
        m.solid(Mat::Charcoal, band(t, 12.3, 0.16), 31.75, 31.98);
        m.edge(arm(s, t[0], 12.3), arm(s, t[1], 12.3), 0.12, 31.0, 32.0);
        for i in 0..=4 {
            let t = t[0] + 0.08 + (t[1] - t[0] - 0.16) * i as f32 / 4.0;
            m.show(
                Mat::Charcoal,
                strip(s, [t - 0.04, t + 0.04], [12.26, 12.34]),
                31.0,
                31.76,
            );
        }
    }
    for t in [[13.6, 21.2], [if s > 0.0 { 25.6 } else { 21.6 }, 30.2]] {
        m.solid(Mat::Pine, band(t, 17.0, 0.42), PIT + 0.38, PIT + 0.46);
        m.edge(arm(s, t[0], 17.05), arm(s, t[1], 17.05), 0.54, PIT - 0.2, PIT + 0.9);
        m.show(Mat::Pine, band(t, 17.24, 0.05), PIT + 0.7, PIT + 1.0);
        for i in 0..=3 {
            let t = t[0] + 0.3 + (t[1] - t[0] - 0.6) * i as f32 / 3.0;
            m.show(
                Mat::Charcoal,
                strip(s, [t - 0.05, t + 0.05], [16.84, 17.16]),
                PIT,
                PIT + 0.38,
            );
        }
    }
}

/// The lines of chairs in a row at one side: beyond the aisle to the bend, and on along the arm. The middle ones belong to the left.
fn chairs(s: f32, k: usize) -> Vec<[Vec2; 2]> {
    let d = row(k)[1] - 0.04;
    let v = -(NEAR + d);
    let (a, b, c) = (
        at(s * (MIDDLE + FREE + 0.3), v),
        bend(s, d),
        arm(s, AISLES[0] - FREE - 0.3, SIDE + d),
    );
    // The seats, which lie before this line, would meet at the bend.
    let mut all = vec![[a, b + (a - b).normalize() * 0.2], [b + (c - b).normalize() * 0.2, c]];
    if s > 0.0 {
        all.push([at(-(MIDDLE - FREE - 0.3), v), at(MIDDLE - FREE - 0.3, v)]);
    }
    all
}

/// A board along a line: how far out from the field its middle is from it.
fn plank(s: &mut Scene, paint: Ink, [a, b]: [Vec2; 2], back: f32, [low, high]: [f32; 2], wide: f32) {
    let run = (b - a).normalize();
    let away = Vec2::new(run.y, -run.x);
    let away = if (PLATE - a).dot(away) > 0.0 { -away } else { away };
    let middle = (a + b) / 2.0 + away * back;
    block(
        s,
        paint,
        lift(middle, (low + high) / 2.0),
        way(run),
        Vec3::new(a.distance(b), high - low, wide),
    );
}

/// A rail of three bars on posts, from one height to another.
pub fn rail(s: &mut Scene, a: Vec2, b: Vec2, [y0, y1]: [f32; 2]) {
    let count = (a.distance(b) / 1.9).ceil().max(1.0) as usize;
    for h in [0.35, 0.7, 1.05] {
        beam(s, STEEL, lift(a, y0 + h), lift(b, y1 + h), 0.045, 0.045);
    }
    for i in 0..=count {
        let f = i as f32 / count as f32;
        let (p, y) = (a.lerp(b, f), y0 + (y1 - y0) * f);
        beam(s, STEEL, lift(p, y - 0.05), lift(p, y + 1.05), 0.045, 0.045);
    }
}

pub fn draw(s: &mut Scene) {
    for side in [-1.0, 1.0] {
        for k in 1..=ROWS {
            let y = high(k);
            for [a, b] in chairs(side, k) {
                let count = (a.distance(b) / 0.53).round().max(1.0) as usize;
                for i in 0..count {
                    let p = |x: f32| a.lerp(b, (i as f32 + 0.5 + x) / count as f32);
                    let seat = [p(-0.42), p(0.42)];
                    plank(s, TEAM_WHITE, seat, -0.26, [y + 0.38, y + 0.44], 0.38);
                    plank(s, TEAM_WHITE, seat, -0.05, [y + 0.44, y + 0.82], 0.05);
                }
            }
            // Benches of aluminium along the arms.
            let d = row(k)[1] - 0.24;
            for (i, w) in [AISLES[0], AISLES[1], AISLES[2], end(side) - 0.2 + FREE]
                .windows(2)
                .enumerate()
            {
                if i > 0 && k < 2 {
                    continue;
                }
                let line = |t: f32| arm(side, t, SIDE + d);
                let (from, to) = (w[0] + FREE, w[1] - FREE);
                plank(s, SEAT, [line(from), line(to)], 0.0, [y + 0.4, y + 0.45], 0.28);
                let count = 4;
                for j in 0..=count {
                    let t = from + 0.3 + (to - from - 0.6) * j as f32 / count as f32;
                    plank(s, STEEL, [line(t - 0.03), line(t + 0.03)], 0.0, [y, y + 0.4], 0.2);
                }
            }
        }
    }
    // Rails: along the front, over the dugouts, and at both ends.
    for w in front(-0.12, CUT - 0.15).windows(2) {
        rail(s, w[0], w[1], [FIRST, FIRST]);
    }
    for side in [-1.0, 1.0] {
        rail(
            s,
            arm(side, CUT + 0.2, 13.77),
            arm(side, end(side), 13.77),
            [high(2) + 0.02; 2],
        );

        let t = end_wall(side);
        rail(
            s,
            arm(side, t, SIDE + row(2)[0]),
            arm(side, t, SIDE + row(ROWS)[1]),
            [high(2) + 0.1, high(ROWS) + 0.1],
        );
    }
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    [([0.0, 2.75], high(2)), ([2.75, 5.45], LEVEL)]
        .into_iter()
        .flat_map(|(d, y)| round(d, end).into_iter().map(move |piece| (piece, y)))
        .collect()
}

#[test]
fn both_dugout_caps_end_inside_the_brickwork() {
    for side in [-1., 1.] {
        let mut model = Model::default();
        dugout(&mut model, side);
        for (w, thick) in [(13.77, 0.14), (13.76, 0.19)] {
            let plan = wound(Model::band(
                arm(side, CUT + 0.12, w),
                arm(side, end(side) - 0.15, w),
                thick,
            ));
            assert!(model.parts.iter().any(|part| part.plan == plan));
        }
    }
}
