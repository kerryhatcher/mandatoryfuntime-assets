//! The roofs of dark metal with standing seams, the flat ones behind the front, the upper storey's, the eaves and the chimneys.

use super::*;

const METAL: Ink = C(0x4b4c50);
const SEAM: Ink = C(0x3c3d41);
const FLAT: Ink = C(0xcfccc3);
const DECK: f32 = 50.5;
const RIDGE: f32 = 52.4;

/// The slopes: their corners `[u, y, v]`, the first two along the eaves from left to right.
fn slopes() -> Vec<[[f32; 3]; 4]> {
    let (eave, low) = (HIGH + 0.15, LOW + 0.12);
    let (r, v) = (7.7, 3.5);
    let mut all = vec![
        // The front range. Its front slope is hidden in the middle by the high wall.
        [
            [-11.6, eave, -0.4],
            [-7.0, eave, -0.4],
            [-7.0, RIDGE, v],
            [-r, RIDGE, v],
        ],
        [[7.0, eave, -0.4], [11.6, eave, -0.4], [r, RIDGE, v], [7.0, RIDGE, v]],
        [
            [-7.0, eave + 0.36, 0.3],
            [7.0, eave + 0.36, 0.3],
            [7.0, RIDGE, v],
            [-7.0, RIDGE, v],
        ],
        [[11.6, eave, -0.4], [11.6, eave, 7.4], [r, RIDGE, v], [r, RIDGE, v]],
        [[11.6, eave, 7.4], [-11.6, eave, 7.4], [-r, RIDGE, v], [r, RIDGE, v]],
        [[-11.6, eave, 7.4], [-11.6, eave, -0.4], [-r, RIDGE, v], [-r, RIDGE, v]],
    ];
    // The wings. Behind the stair the roof ends at its wall.
    let step = low + (DECK - low) * (14.75 - 13.3) / 3.85;
    all.extend([
        [
            [11.6, low, 7.1],
            [11.6, low, 14.75],
            [7.7, DECK, 10.9],
            [7.7, DECK, 6.9],
        ],
        [
            [11.6, low, 14.75],
            [5.2, low, 14.75],
            [5.2, DECK, 10.9],
            [7.7, DECK, 10.9],
        ],
        [
            [5.2, low, 14.75],
            [3.55, low, 14.75],
            [3.55, step, 13.3],
            [5.2, step, 13.3],
        ],
        [
            [-3.55, low, 14.75],
            [-9.9, low, 14.75],
            [-6.1, DECK, 10.9],
            [-3.55, DECK, 10.9],
        ],
        [
            [-9.9, low, 14.75],
            [-9.9, low, 7.1],
            [-6.1, DECK, 6.9],
            [-6.1, DECK, 10.9],
        ],
    ]);
    all
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([-7.0, 0.0, 7.0, 0.35]), 54.2),
        (area([-11.2, 0.0, 11.2, 7.2]), RIDGE),
        (area([-9.5, 7.2, 11.2, 14.35]), DECK),
        (area([-3.55, 10.85, 3.55, 16.05]), 52.25),
        (area([1.95, 7.6, 5.05, 13.15]), 52.25),
    ]
}

pub fn draw(s: &mut Scene) {
    for slope in slopes() {
        SITE.slope(s, [METAL, C(0xb9ab8c)], &slope);
        seams(s, &slope);
    }
    // The flat deck, open over the round hall.
    let ([u0, v0, u1, v1], [cu, cv]) = ([-6.1, 6.9, 7.7, 10.86], ROUND);
    let hole = 0.42;
    for r in [
        [u0, v0, cu - hole, v1],
        [cu + hole, v0, 1.94, v1],
        [1.94, v0, 5.06, 7.6],
        [5.06, v0, u1, v1],
        [cu - hole, v0, cu + hole, cv - hole],
        [cu - hole, cv + hole, cu + hole, v1],
    ] {
        SITE.level(
            s,
            FLAT,
            &[[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]],
            DECK,
            true,
        );
    }
    let p = SITE.at(cu, cv).to_array();
    lathe(
        s,
        FLAT,
        p,
        &[(DECK - 0.05, 0.62), (DECK + 0.3, 0.62), (DECK + 0.32, 0.55)],
        20,
        0.0,
    );
    lathe(
        s,
        C(0x8fa6b3),
        p,
        &[
            (DECK + 0.32, 0.55),
            (DECK + 0.45, 0.42),
            (DECK + 0.52, 0.2),
            (DECK + 0.54, 0.02),
        ],
        20,
        0.0,
    );
    // The gutter behind the high wall, and the flat part behind its middle.
    SITE.level(
        s,
        FLAT,
        &[[-7.0, 0.35], [7.0, 0.35], [7.0, 0.75], [-7.0, 0.75]],
        HIGH + 0.75,
        true,
    );
    SITE.cuboid(s, FLAT, [-2.1, 2.1], [HIGH + 0.4, 52.3], [0.34, 3.2]);
    ridges(s);
    eaves(s);
    upper(s);
    chimneys(s);
}

/// The ribs where the sheets of metal meet, up the slope.
fn seams(s: &mut Scene, slope: &[[f32; 3]; 4]) {
    let [a, b, c, d] = slope.map(|[u, y, v]| SITE.p3(u, y, v));
    let (along, long) = ((b - a).normalize(), a.distance(b));
    // How far along the eaves the top of the slope starts and ends.
    let (from, to) = ((d - a).dot(along), (c - a).dot(along));
    let up = d - a - along * from;
    let count = (long / 0.44).round() as usize;
    for i in 1..count {
        let x = long * i as f32 / count as f32;
        let t: f32 = if x < from {
            x / from
        } else if x > to {
            (long - x) / (long - to)
        } else {
            1.0
        };
        if t > 0.03 {
            let foot = a + along * x + Vec3::Y * 0.012;
            beam(s, SEAM, foot, foot + up * (t - 0.005), [0.025, 0.045]);
        }
    }
}

/// The caps over the hips and the ridge.
fn ridges(s: &mut Scene) {
    let mut cap = |a: [f32; 3], b: [f32; 3]| {
        beam(
            s,
            SEAM,
            SITE.p3(a[0], a[1] + 0.02, a[2]),
            SITE.p3(b[0], b[1] + 0.02, b[2]),
            [0.13, 0.05],
        )
    };
    let (eave, low) = (HIGH + 0.15, LOW + 0.12);
    cap([-7.7, RIDGE, 3.5], [7.7, RIDGE, 3.5]);
    for way in [-1.0, 1.0] {
        for v in [-0.4, 7.4] {
            cap([11.6 * way, eave, v], [7.7 * way, RIDGE, 3.5]);
        }
    }
    cap([11.6, low, 14.75], [7.7, DECK, 10.9]);
    cap([-9.9, low, 14.75], [-6.1, DECK, 10.9]);
}

/// The cornices under the eaves, the gutters and the down pipes.
fn eaves(s: &mut Scene) {
    let (high, low) = (HIGH, LOW);
    // From the wall to the edge, going round each roof as seen from outside, from left to right.
    let lines: [(&[[f32; 2]], f32); 4] = [
        (&[[-11.2, 7.2], [-11.2, 0.0], [-7.05, 0.0]], high),
        (&[[7.05, 0.0], [11.2, 0.0], [11.2, 7.2]], high),
        (&[[11.2, 7.25], [11.2, 14.35], [3.55, 14.35]], low),
        (&[[-3.55, 14.35], [-9.5, 14.35], [-9.5, 7.25]], low),
    ];
    for (line, y) in lines {
        let wide = 0.38;
        SITE.run(s, CREAM, line, [-0.02, 0.1], [y - 0.32, y - 0.12]);
        SITE.run(s, CREAM, line, [-0.02, wide - 0.06], [y - 0.12, y + 0.02]);
        SITE.run(s, C(0xd2c49b), line, [wide - 0.07, wide + 0.05], [y + 0.02, y + 0.13]);
    }
    for [u, v, y] in DOWN {
        let p = SITE.at(u, v).to_array();
        drum(s, C(0xd8cfb8), p, (43.3, 0.045), (y, 0.045), 8, 0.0);
    }
}

/// The down pipes at the corners.
pub const DOWN: [[f32; 3]; 6] = [
    [-7.12, -0.07, 49.9],
    [7.12, -0.07, 49.9],
    [-9.6, 14.2, 48.2],
    [11.3, 14.2, 48.2],
    [-3.68, 14.5, 48.2],
    [3.68, 14.5, 48.2],
];

/// The low white roofs over the upper storey, and their cornice.
fn upper(s: &mut Scene) {
    let y = ATTIC;
    for r in [[-3.55, 10.85, 3.55, 16.05], [1.95, 7.6, 5.05, 13.15]] {
        let [u0, v0, u1, v1] = r;
        let by = 0.36;
        SITE.hip(
            s,
            C(0xd8d5cd),
            [u0 - by, v0 - by, u1 + by, v1 + by],
            [u0 + 1.3, v0 + 1.3, u1 - 1.3, v1 - 1.3],
            [y + 0.12, y + 0.4],
        );
    }
    let around = [
        [-3.55, 10.85],
        [1.95, 10.85],
        [1.95, 7.6],
        [5.05, 7.6],
        [5.05, 13.15],
        [3.55, 13.15],
        [3.55, 16.05],
        [-3.55, 16.05],
        [-3.55, 10.85],
    ];
    // A cornice under them, wall by wall.
    for w in around.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        for (out, low, high) in [(0.1, -0.22, -0.06), (0.36, -0.06, 0.07), (0.42, 0.07, 0.15)] {
            slab(
                s,
                CREAM,
                f,
                [-half - 0.004, half + 0.004],
                [y + low, y + high],
                [-0.02, out],
            );
        }
    }
    for w in [
        [-3.55, 16.05],
        [3.55, 16.05],
        [-3.55, 10.85],
        [5.05, 7.6],
        [5.05, 13.15],
        [1.95, 7.6],
    ] {
        let [u, v] = w;
        let (du, dv) = (if u < 1.96 { -1.0 } else { 1.0 }, if v > 11.0 { 1.0 } else { -1.0 });
        let span = |x: f32, way: f32, by: f32| [x.min(x + way * by), x.max(x + way * by)];
        SITE.cuboid(s, CREAM, span(u, du, 0.358), [y - 0.058, y + 0.068], span(v, dv, 0.358));
        SITE.cuboid(s, CREAM, span(u, du, 0.418), [y + 0.072, y + 0.148], span(v, dv, 0.418));
    }
}

fn chimneys(s: &mut Scene) {
    let brick = C(0xa5644b);
    for u in [-6.75, 6.75] {
        SITE.cuboid(s, brick, [u - 0.38, u + 0.38], [51.2, 53.0], [2.75, 4.0]);
        SITE.cuboid(s, C(0xb87a5e), [u - 0.44, u + 0.44], [53.0, 53.16], [2.69, 4.06]);
        SITE.cuboid(s, brick, [u - 0.36, u + 0.36], [53.16, 53.3], [2.77, 3.98]);
        SITE.cuboid(s, BLACK, [u - 0.18, u + 0.18], [53.3, 53.31], [3.0, 3.75]);
    }
    // That of the sun parlor.
    SITE.cuboid(s, STUCCO, [-3.85, -3.3], [50.0, 53.1], [12.8, 14.0]);
    SITE.cuboid(s, CREAM, [-3.92, -3.23], [53.1, 53.24], [12.73, 14.07]);
    // Vents on the deck.
    for u in [-3.3, 6.6] {
        lathe(
            s,
            C(0x5d5a55),
            SITE.at(u, 8.4).to_array(),
            &[
                (DECK, 0.14),
                (DECK + 0.5, 0.14),
                (DECK + 0.5, 0.3),
                (DECK + 0.62, 0.24),
                (DECK + 0.8, 0.05),
            ],
            14,
            0.0,
        );
    }
}
