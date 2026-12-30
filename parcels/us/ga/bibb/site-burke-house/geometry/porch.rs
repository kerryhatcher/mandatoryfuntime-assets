//! The porch: part of a circle round the tower, a straight part to the steps, and a roof over the drive at the side.

use super::*;

/// The middle of the round part, and how far out its columns stand.
const CENTRE: [f32; 2] = [-5.4, 0.2];
const LINE: f32 = 4.35;
/// The round part ends at this `u` in front, and at this `v` at the side.
const ENDS: [f32; 2] = [-2.2, 3.4];
/// The row of columns of the straight part, and where it meets the round one.
const ROW: f32 = -1.95;
const TURN: f32 = -1.5;
const TOP: f32 = 43.9;
const LOW_TOP: f32 = 43.6;
const RAIL: f32 = 0.85;
/// The end of the porch at the side.
const LAST: f32 = 6.8;
/// The roof over the drive.
const DRIVE: [f32; 4] = [-12.9, 3.6, -8.75, 8.0];

/// The curve of the round part at `r`, from its right end to its left.
fn curve(r: f32) -> Vec<[f32; 2]> {
    let from = -((ENDS[0] - CENTRE[0]) / r).asin();
    let to = std::f32::consts::PI - (((ENDS[1] - CENTRE[1]) / r).acos());
    (0..=24)
        .map(|i| from + (to - from) * i as f32 / 24.0)
        .map(|a| [CENTRE[0] - r * a.sin(), CENTRE[1] - r * a.cos()])
        .collect()
}

/// The parts of the porch in the frame of the house, `grow` wider than the lines of columns.
fn parts(grow: f32) -> Vec<Vec<[f32; 2]>> {
    let line = curve(LINE + grow);
    let (a, b) = (line[0], line[24]);
    // The chord between its ends, where it passes the front wall.
    let t = (FRONT - a[1]) / (b[1] - a[1]);
    let on = [a[0] + (b[0] - a[0]) * t, FRONT];
    let inner = WEST + 0.1;
    vec![
        line,
        vec![a, [ENDS[0], FRONT], on],
        vec![on, [inner, FRONT], [inner, ENDS[1]], b],
        vec![b, [inner, ENDS[1]], [inner, LAST], [b[0], LAST]],
        vec![a, [TURN + grow, a[1]], [TURN + grow, FRONT], [ENDS[0], FRONT]],
        vec![
            [TURN + grow, ROW - grow],
            [SIDE, ROW - grow],
            [SIDE, FRONT],
            [TURN + grow, FRONT],
        ],
    ]
}

pub fn decks() -> Vec<Vec<[f32; 2]>> {
    parts(0.3).iter().map(|p| FRAME.outline(p)).collect()
}

/// The line of the round part's columns, with the way back to the walls at both ends.
fn outer() -> Vec<[f32; 2]> {
    let line = curve(LINE);
    let front = line[0][1];
    let side = line[24][0];
    let mut all = vec![[TURN, front]];
    all.extend(line);
    all.push([side, LAST]);
    all
}

fn columns() -> Vec<([f32; 2], f32)> {
    let round = |degrees: f32| {
        let a = degrees.to_radians();
        [CENTRE[0] - LINE * a.sin(), CENTRE[1] - LINE * a.cos()]
    };
    let line = curve(LINE);
    let mut all: Vec<_> = [
        round(8.0),
        round(22.0),
        round(64.0),
        round(78.0),
        round(112.0),
        line[24],
        [TURN, line[0][1]],
        [ENDS[0] - 0.1, line[0][1] - 0.05],
        [line[24][0], LAST - 0.2],
    ]
    .map(|p| (p, TOP - 0.95))
    .to_vec();
    all.extend([[TURN + 0.35, ROW], [DOOR - 1.1, ROW], [SIDE - 0.22, ROW]].map(|p| (p, LOW_TOP - 0.85)));
    all
}

/// The line of the rail. It stops at the steps.
fn rail() -> Vec<[f32; 2]> {
    let mut all = vec![[DOOR - 1.1, ROW], [TURN, ROW]];
    all.extend(outer());
    all
}

/// The same line, moved `by` to the outside, which is on its left for one who comes from the steps.
fn offset(line: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let way = |i: usize| {
        let d = (Vec2::from(line[i + 1]) - Vec2::from(line[i])).normalize();
        Vec2::new(-d.y, d.x)
    };
    (0..line.len())
        .map(|i| {
            let a = way(i.min(line.len() - 2));
            let b = way(i.saturating_sub(1).min(line.len() - 2));
            let mid = (a + b).normalize();
            (Vec2::from(line[i]) + mid * by / mid.dot(a)).to_array()
        })
        .collect()
}

/// A moulding that runs along a line, between two distances out from it.
fn run(s: &mut Scene, paint: Ink, line: &[[f32; 2]], [near, far]: [f32; 2], [low, high]: [f32; 2]) {
    let (a, b) = (offset(line, near), offset(line, far));
    let at = |p: [f32; 2], y: f32| p3(p[0], y, p[1]);
    for i in 1..line.len() {
        let j = i - 1;
        let middle = at(line[i], low).lerp(at(line[j], low), 0.5);
        let out = (at(b[i], low) + at(b[j], low) - at(a[i], low) - at(a[j], low)).normalize() * 500.0;
        sheet3(
            s,
            paint,
            &[at(b[j], low), at(b[i], low), at(b[i], high), at(b[j], high)],
            middle + out,
        );
        sheet3(
            s,
            paint,
            &[at(a[j], low), at(a[i], low), at(a[i], high), at(a[j], high)],
            middle - out,
        );
        sheet3(
            s,
            paint,
            &[at(a[j], high), at(a[i], high), at(b[i], high), at(b[j], high)],
            middle + Vec3::Y * 500.0,
        );
        sheet3(
            s,
            paint,
            &[at(a[j], low), at(a[i], low), at(b[i], low), at(b[j], low)],
            middle - Vec3::Y * 500.0,
        );
    }
}

/// Places every so often along a line, with the way along it there.
fn every(line: &[[f32; 2]], gap: f32) -> Vec<(Vec2, Vec2)> {
    line.windows(2)
        .flat_map(|w| {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            let count = ((a.distance(b) / gap).round() as usize).max(1);
            (0..count).map(move |i| (a.lerp(b, (i as f32 + 0.5) / count as f32), (b - a).normalize()))
        })
        .collect()
}

/// The beam over the columns, with its cornice on brackets.
fn beam(s: &mut Scene, line: &[[f32; 2]], top: f32, tall: f32) {
    run(s, CREAM, line, [-0.17, 0.17], [top - tall, top - 0.3]);
    run(s, PALE, line, [0.17, 0.2], [top - tall + 0.22, top - tall + 0.27]);
    run(s, CREAM, line, [-0.17, 0.5], [top - 0.14, top]);
    run(s, CREAM, line, [-0.17, 0.24], [top - 0.3, top - 0.14]);
    let edge = offset(line, 0.35);
    for (p, d) in every(&edge, 0.36) {
        block(
            s,
            CREAM,
            p3(p.x, top - 0.19, p.y),
            level(FRAME.u * d.x + FRAME.v * d.y),
            Vec3::new(0.11, 0.1, 0.22),
        );
    }
    let edge = offset(line, 0.2);
    for (p, d) in every(&edge, 0.13) {
        block(
            s,
            CREAM,
            p3(p.x, top - 0.36, p.y),
            level(FRAME.u * d.x + FRAME.v * d.y),
            Vec3::new(0.06, 0.08, 0.06),
        );
    }
}

/// A fluted column with a leafy capital.
fn column(s: &mut Scene, [u, v]: [f32; 2], foot: f32, top: f32) {
    let p = at(u, v);
    let spot = [p.x, p.y];
    cuboid(
        s,
        CREAM,
        [u - 0.21, u + 0.21],
        [foot, foot + 0.08],
        [v - 0.21, v + 0.21],
    );
    lathe(
        s,
        CREAM,
        spot,
        &[
            (foot + 0.08, 0.2),
            (foot + 0.16, 0.2),
            (foot + 0.2, 0.17),
            (top - 0.42, 0.14),
        ],
        16,
        0.0,
    );
    lathe(
        s,
        PALE,
        spot,
        &[
            (top - 0.42, 0.16),
            (top - 0.38, 0.16),
            (top - 0.36, 0.14),
            (top - 0.24, 0.19),
            (top - 0.23, 0.15),
            (top - 0.08, 0.22),
        ],
        8,
        0.0,
    );
    cuboid(s, CREAM, [u - 0.21, u + 0.21], [top - 0.08, top], [v - 0.21, v + 0.21]);
    for i in 0..10 {
        let a = std::f32::consts::TAU * i as f32 / 10.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        block(
            s,
            PALE,
            Vec3::new(p.x, (foot + top) / 2.0 - 0.1, p.y) + out * 0.158,
            out,
            Vec3::new(0.02, top - foot - 0.85, 0.025),
        );
    }
}

pub fn draw(s: &mut Scene) {
    for (p, top) in columns() {
        column(s, p, FLOOR, top);
    }
    let mut line = vec![[TURN, FRONT]];
    line.extend(outer());
    beam(s, &line, TOP, 0.95);
    beam(s, &[[SIDE, ROW], [TURN + 0.5, ROW]], LOW_TOP, 0.85);
    // The rail, on balusters like small vases.
    let line = rail();
    run(s, CREAM, &line, [-0.08, 0.08], [FLOOR + RAIL - 0.09, FLOOR + RAIL]);
    run(s, CREAM, &line, [-0.07, 0.07], [FLOOR + 0.05, FLOOR + 0.14]);
    for (p, _) in every(&line, 0.2) {
        let p = at(p.x, p.y);
        let y = FLOOR + 0.14;
        lathe(
            s,
            CREAM,
            [p.x, p.y],
            &[
                (y, 0.05),
                (y + 0.06, 0.05),
                (y + 0.08, 0.025),
                (y + 0.22, 0.062),
                (y + 0.42, 0.024),
                (y + 0.52, 0.03),
                (y + 0.56, 0.05),
                (y + 0.62, 0.05),
            ],
            6,
            0.0,
        );
    }
    // The flat roof, and the blue ceiling.
    for (i, part) in parts(0.3).iter().enumerate() {
        let top = if i == 5 { LOW_TOP } else { TOP };
        let at = |y: f32| -> Vec<Vec3> { part.iter().map(|p| p3(p[0], y, p[1])).collect() };
        sheet3(s, C(0xb2b8bb), &at(top + 0.02), p3(-3.0, 900.0, 0.0));
        sheet3(s, C(0xb6c3c6), &at(top - 0.8), p3(-3.0, -900.0, 0.0));
    }
    for (u, v) in [(-3.0, -2.4), (-7.6, -1.6), (DOOR - 0.6, -0.6)] {
        let p = at(u, v);
        drum(s, M(Mat::Charcoal), [p.x, p.y], (42.6, 0.012), (42.8, 0.012), 4, 0.0);
        drum(s, M(Mat::LitGlass), [p.x, p.y], (42.3, 0.07), (42.55, 0.1), 6, 0.0);
        drum(s, M(Mat::Charcoal), [p.x, p.y], (42.55, 0.12), (42.65, 0.02), 6, 0.0);
    }
    over_the_drive(s);
}

fn over_the_drive(s: &mut Scene) {
    let [u0, v0, u1, v1] = DRIVE;
    let line = [
        [u1, v0 + 0.5],
        [u0 + 0.5, v0 + 0.5],
        [u0 + 0.5, v1 - 0.5],
        [u1, v1 - 0.5],
    ];
    beam(s, &line, TOP - 0.03, 0.85);
    let corners = [
        [u0 + 0.2, v0 + 0.2],
        [u1, v0 + 0.2],
        [u1, v1 - 0.2],
        [u0 + 0.2, v1 - 0.2],
    ];
    let at = |y: f32| corners.map(|[u, v]| p3(u, y, v));
    sheet3(s, C(0xb2b8bb), &at(TOP - 0.01), p3(-11.0, 900.0, 6.0));
    sheet3(s, C(0xb6c3c6), &at(TOP - 0.8), p3(-11.0, -900.0, 6.0));
    for v in [v0 + 0.5, v1 - 0.5] {
        cuboid(
            s,
            CREAM,
            [u0 + 0.12, u0 + 1.28],
            [FOOT, FLOOR - 0.12],
            [v - 0.33, v + 0.33],
        );
        cuboid(
            s,
            CREAM,
            [u0 + 0.08, u0 + 1.32],
            [FLOOR - 0.12, FLOOR],
            [v - 0.37, v + 0.37],
        );
        for u in [u0 + 0.4, u0 + 1.0] {
            column(s, [u, v], FLOOR, TOP - 0.88);
        }
    }
}
