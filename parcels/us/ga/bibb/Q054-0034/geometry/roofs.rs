//! The low roofs with their deep eaves, and the ceilings. Places are `[u, v]`.

use super::*;

/// A slope: its eave from one end to the other, and its ridge in the same order, as `[u, y, v]`.
type Slope = [[f32; 3]; 4];

const FRONT: f32 = -3.1;
const BACK: f32 = 5.2;
/// The ridge over the dining room and the kitchen.
const SPINE: [f32; 2] = [1.5, 43.03];
const WEST: [f32; 2] = [-2.4, 42.0];
const EAST: [f32; 2] = [5.3, 42.03];

/// The slopes, and the two ends of each that show their edge: at the first and at the second corner of the eave.
fn slopes() -> Vec<(Slope, [bool; 2])> {
    let (n, s) = (-10.1, 10.2);
    let front = |[a, b]: [f32; 2], v: f32| {
        [
            [a, front_roof(v), v],
            [b, front_roof(v), v],
            [b, 43.0, FRONT],
            [a, 43.0, FRONT],
        ]
    };
    let back = |v: f32| {
        [
            [-9.55, back_roof(v), v],
            [7.65, back_roof(v), v],
            [7.65, 43.1, BACK],
            [-9.55, 43.1, BACK],
        ]
    };
    vec![
        (front([n, s], -6.3), [true; 2]),
        (front([n, SPINE[0]], 0.25), [true, false]),
        (front([SPINE[0], s], -0.55), [false, true]),
        (back(1.5), [true; 2]),
        (back(8.85), [true; 2]),
        // Over the dining room, down to where its slopes meet those of the wings.
        (
            [
                [WEST[0], WEST[1], 0.2],
                [WEST[0], WEST[1], 1.52],
                [SPINE[0], SPINE[1], BACK - 0.2],
                [SPINE[0], SPINE[1], FRONT],
            ],
            [false; 2],
        ),
        (
            [
                [EAST[0], EAST[1], -0.6],
                [EAST[0], EAST[1], 1.52],
                [SPINE[0], SPINE[1], BACK - 0.2],
                [SPINE[0], SPINE[1], FRONT],
            ],
            [false; 2],
        ),
    ]
}

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([-9.7, -6.0, 9.7, -0.6]), 42.8),
        (area([-9.1, 2.0, 7.2, 8.1]), 42.9),
        (area([-1.0, -0.6, 4.3, 2.0]), 42.8),
    ]
}

/// The colours of a roof: its shingles, the line under each course, the boards below and those along its edges.
pub struct Cover {
    pub inks: [Ink; 4],
    pub line: Ink,
    pub soffit: Ink,
    pub fascia: Ink,
}

const COVER: Cover = Cover {
    inks: [C(0x55504b), C(0x5d5751), C(0x4f4a46), C(0x625b53)],
    line: C(0x38342f),
    soffit: SOFFIT,
    fascia: FASCIA,
};

/// Shingles in courses over boards. `c` is the slope's eave from one end to the other, and its ridge from the other to the
/// one. `ends` are those that show their edge.
pub fn shingles(s: &mut Scene, c: [Vec3; 4], cover: &Cover, ends: [bool; 2], dice: &mut Dice) {
    let up = Vec3::Y * 500.0;
    let long = (c[3] - c[0]).length().max((c[2] - c[1]).length());
    let count = (long / 0.28).round().max(2.0) as usize;
    let edge = |t: f32| [c[0].lerp(c[3], t), c[1].lerp(c[2], t)];
    let raise = Vec3::Y * 0.014;
    let out = (c[0] - c[3]).with_y(0.0).normalize_or(Vec3::X) * 500.0;
    for i in 0..count {
        let ([a, b], [p, q]) = (edge(i as f32 / count as f32), edge((i + 1) as f32 / count as f32));
        let parts = ((b - a).length().max((q - p).length()) / 1.0).ceil().max(1.0) as usize;
        for k in 0..parts {
            let (t, w) = (k as f32 / parts as f32, (k + 1) as f32 / parts as f32);
            let corners = [a.lerp(b, t) + raise, a.lerp(b, w) + raise, p.lerp(q, w), p.lerp(q, t)];
            sheet3(
                s,
                cover.inks[(dice.roll() * 4.0) as usize % 4],
                &corners,
                corners[0] + up,
            );
        }
        sheet3(
            s,
            cover.line,
            &[a + raise, b + raise, b - raise * 0.1, a - raise * 0.1],
            a + out,
        );
    }
    let deep = Vec3::Y * 0.1;
    let below = c.map(|p| p - deep);
    sheet3(s, cover.soffit, &below, below[0] - up);
    // The boards along the eave and up the ends.
    let board = Vec3::Y * 0.2;
    sheet3(s, cover.fascia, &[c[0], c[1], c[1] - board, c[0] - board], c[0] + out);
    sheet3(s, cover.fascia, &[c[0], c[1], c[1] - board, c[0] - board], c[0] - out);
    for (i, j, way) in [(0, 3, c[0] - c[1]), (1, 2, c[1] - c[0])] {
        if ends[i.min(1)] {
            for side in [500.0, -500.0] {
                sheet3(
                    s,
                    cover.fascia,
                    &[c[i] + raise, c[j] + raise, c[j] - board, c[i] - board],
                    c[i] + way.normalize_or(Vec3::X) * side,
                );
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(49);
    for (slope, ends) in slopes() {
        shingles(s, slope.map(|[u, y, v]| SITE.p3(u, y, v)), &COVER, ends, &mut dice);
    }
    for (r, y) in [
        ([-10.1, FRONT - 0.12, 10.2, FRONT + 0.12], 43.0),
        ([-9.55, BACK - 0.12, 7.65, BACK + 0.12], 43.1),
        ([SPINE[0] - 0.12, FRONT, SPINE[0] + 0.12, BACK], SPINE[1]),
    ] {
        cube_on(s, C(0x57514b), r, [y - 0.05, y + 0.03]);
    }
    rafters(s);
    ceilings(s);
    for ([u, v], y) in [([-4.6, -1.4], 42.5), ([-0.9, 3.2], 42.5), ([5.6, 3.6], 42.6)] {
        drum(
            s,
            M(Mat::Metal),
            at(u, v).to_array(),
            (y - 0.1, 0.05),
            (y + 0.42, 0.05),
            10,
            0.0,
        );
    }
}

/// The rafters that show under the porch and the carport.
fn rafters(s: &mut Scene) {
    let mut bar = |u: f32, from: f32, to: f32, roof: fn(f32) -> f32| {
        let p = |v: f32| SITE.p3(u, roof(v) - 0.16, v);
        beam(s, SOFFIT, p(from), p(to), [0.05, 0.12]);
    };
    for i in 0..5 {
        let u = -9.2 + 0.81 * i as f32;
        bar(u, -6.25, FRONT, front_roof);
        bar(u, FRONT, 0.2, front_roof);
    }
    for i in 0..10 {
        let u = -5.35 + 0.81 * i as f32;
        bar(u, -6.25, -4.42, front_roof);
        if u < -1.1 {
            bar(u, -1.62, 0.2, front_roof);
        }
    }
    for i in 0..8 {
        bar(3.75 + 0.8 * i as f32, -1.6, -0.6, front_roof);
    }
    // The beams on the posts.
    for (r, y) in [
        ([-9.68, -6.06, 2.6, -5.94], front_roof(-6.0) - 0.22),
        ([-9.68, -0.06, -1.9, 0.06], front_roof(0.0) - 0.22),
        ([-9.66, FRONT - 0.05, -5.8, FRONT + 0.05], 42.78),
    ] {
        cube_on(s, TRIM, r, [y - 0.17, y]);
    }
}

fn ceilings(s: &mut Scene) {
    let white = C(0xdbd6c6);
    let level = |s: &mut Scene, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: f32| {
        SITE.level(s, ink, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y, false)
    };
    // The kitchen, the dining room and foyer, the hall and the baths.
    level(s, white, [-5.72, -4.3, 1.3, -1.7], FLAT);
    level(s, white, [-1.0, -1.7, 1.3, 2.05], FLAT);
    // Boards over the foyer and the dining room.
    for i in 0..20 {
        let u = 1.3 + 0.15 * i as f32;
        let ink = [C(0x93703f), C(0x9b7846), C(0x8b693b)][i * 5 % 3];
        level(
            s,
            ink,
            [u, if u < 2.55 { -4.3 } else { -1.6 }, u + 0.143, 2.05],
            FLAT + 0.004,
        );
    }
    level(s, C(0x4a3520), [1.3, -4.3, 2.6, -1.6], FLAT + 0.02);
    level(s, C(0x4a3520), [1.3, -1.6, 4.3, 2.05], FLAT + 0.02);
    level(s, white, [-9.0, 2.1, 7.1, 4.7], FLAT + 0.008);
    // The living room and the bedrooms are open to the roof.
    let slope = |s: &mut Scene, ink: Ink, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2], roof: fn(f32) -> f32, by: f32| {
        let p = |u: f32, v: f32| SITE.p3(u, roof(v) - by, v);
        let c = [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)];
        sheet3(s, ink, &c, c[0] - Vec3::Y * 500.0);
    };
    for v in [[-6.0, FRONT], [FRONT, -1.6]] {
        slope(s, OLIVE, [2.6, 9.6], v, front_roof, 0.2);
    }
    for v in [[4.65, BACK], [BACK, 8.1]] {
        slope(s, white, [-9.1, 7.2], v, back_roof, 0.18);
    }
    // The beams where the flat ceiling meets the sloping one.
    cube_on(s, OLIVE, [2.52, -3.95, 2.6, -1.6], [FLAT - 0.12, 42.78]);
    cube_on(
        s,
        OLIVE,
        [2.6, -1.66, 4.3, -1.56],
        [FLAT - 0.12, front_roof(-1.6) - 0.15],
    );
    // The strips along the walls of the bedrooms that hide lamps.
    for [u0, u1] in [[-9.0, -4.35], [-4.25, -0.55], [-0.45, 3.6], [3.7, 7.1]] {
        cube_on(s, white, [u0, 7.72, u1, 7.76], [FLOOR + 2.18, FLOOR + 2.32]);
        SITE.level(
            s,
            M(Mat::LitGlass),
            &[[u0, 7.78], [u1, 7.78], [u1, 7.92], [u0, 7.92]],
            FLOOR + 2.24,
            true,
        );
        cube_on(s, white, [u0, 7.74, u1, 7.97], [FLOOR + 2.18, FLOOR + 2.2]);
    }
}
