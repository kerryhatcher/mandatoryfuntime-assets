//! The eighteen columns, the beam with its vine in stucco, the cornice, and the steps.

use super::*;

const R: f32 = 0.38;
/// The lines of the columns: in front, at the left and at the right.
const NEAR: f32 = 0.75;
const LEFT: f32 = -10.6;
const RIGHT: f32 = 11.4;
const EVERY: f32 = 3.05;

fn columns() -> Vec<[f32; 2]> {
    let front = (0..8).map(|i| [LEFT + (RIGHT - LEFT) * i as f32 / 7.0, NEAR]);
    let right = (1..7).map(|i| [RIGHT, NEAR + EVERY * i as f32]);
    let left = (1..5).map(|i| [LEFT, NEAR + EVERY * i as f32]);
    front.chain(right).chain(left).collect()
}

/// The face of the beam, from the back of the left side round to where it meets the wall at the right.
fn beam() -> [[f32; 2]; 5] {
    let out = 0.4;
    [
        [LEFT - out, ROOM[3]],
        [LEFT - out, NEAR - out],
        [RIGHT + out, NEAR - out],
        [RIGHT + out, NEAR + EVERY * 6.0 + out],
        [HOUSE[2], NEAR + EVERY * 6.0 + out],
    ]
}

/// The low walls beside the steps.
const PIERS: [f32; 2] = [-2.25, 3.05];

pub fn draw(s: &mut Scene) {
    for c in columns() {
        corinthian(s, &PAINT, &SITE, c, [FLOOR, CAPS], R);
    }
    let line = beam();
    for (paint, out, y) in [
        (WHITE, [-0.8, 0.0], [CAPS, CAPS + 0.22]),
        (WHITE, [-0.8, 0.04], [CAPS + 0.22, CAPS + 0.42]),
        (SHADE, [-0.8, 0.1], [CAPS + 0.42, CAPS + 0.5]),
        (WHITE, [-0.8, 0.0], [CAPS + 0.5, 52.42]),
        (WHITE, [0.0, 0.12], [52.42, 52.54]),
        (WHITE, [0.0, 0.5], [52.66, 52.84]),
        (SHADE, [0.0, 0.62], [52.84, TOP]),
    ] {
        SITE.run(s, paint, &line, out, y);
    }
    for w in line.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        let count = (half * 2.0 / 0.24) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            slab(s, WHITE, f, [u - 0.07, u + 0.07], [52.52, 52.66], [0.0, 0.24]);
        }
        vine(s, f, half);
    }
    // The ceiling is in panels between beams.
    for [u0, v0, u1, v1] in DECKS {
        SITE.level(
            s,
            C(0xd9d6cb),
            &[[u0 + 0.7, v0], [u1 - 0.6, v0], [u1 - 0.6, v1], [u0 + 0.7, v1]],
            CAPS + 0.36,
            false,
        );
    }
    for i in 0..8 {
        let u = LEFT + (RIGHT - LEFT) * i as f32 / 7.0;
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.14, u + 0.14],
            [CAPS + 0.17, CAPS + 0.38],
            [NEAR + 0.4, HOUSE[1]],
        );
    }
    for i in 1..6 {
        let v = NEAR + EVERY * i as f32;
        SITE.cuboid(
            s,
            WHITE,
            [HOUSE[2], RIGHT - 0.4],
            [CAPS + 0.17, CAPS + 0.38],
            [v - 0.14, v + 0.14],
        );
        if v < ROOM[1] - 1.0 {
            SITE.cuboid(
                s,
                WHITE,
                [LEFT + 0.4, HOUSE[0]],
                [CAPS + 0.17, CAPS + 0.38],
                [v - 0.14, v + 0.14],
            );
        }
    }
    foot(s);
}

/// A vine that winds along the frieze, with a flower in each bend.
fn vine(s: &mut Scene, f: Face, half: f32) {
    let (middle, tall) = (52.0, 0.24);
    let bends = (half * 2.0 / 0.95).round().max(1.0) as usize;
    let long = half * 2.0 / bends as f32;
    let steps = bends * 6;
    let at = |i: usize, off: f32| {
        let t = i as f32 / 6.0;
        [-half + t * long, middle + (t * std::f32::consts::PI).sin() * tall + off]
    };
    let (low, high): (Vec<_>, Vec<_>) = (0..=steps).map(|i| (at(i, -0.03), at(i, 0.03))).unzip();
    band(s, WHITE, f, &low, &high, [0.0, 0.05]);
    for i in 0..bends {
        let u = -half + (i as f32 + 0.5) * long;
        let v = middle - if i % 2 == 0 { 0.1 } else { -0.1 };
        disc(s, WHITE, f, [u, v], 0.13, 0.045);
        disc(s, SHADE, f, [u, v], 0.055, 0.06);
        for way in [-1.0, 1.0] {
            bar(
                s,
                WHITE,
                f,
                [u + way * 0.12, v],
                [u + way * 0.33, v - (middle - v).signum() * 0.12],
                0.07,
                [0.0, 0.035],
            );
        }
    }
}

/// The plastered foot of the porch, piers under the columns at the right, and the walls beside the steps with urns.
fn foot(s: &mut Scene) {
    for i in 0..7 {
        let v = NEAR + EVERY * i as f32;
        SITE.cuboid(s, WHITE, [11.9, 12.3], [FOOT, FLOOR - 0.12], [v - 0.5, v + 0.5]);
        SITE.cuboid(s, SHADE, [11.9, 12.36], [42.1, 42.2], [v - 0.56, v + 0.56]);
    }
    let front = SITE.facing(0.0);
    for u in [[-11.3, PIERS[0] - 0.4], [PIERS[1] + 0.4, 12.0]] {
        slab(s, SHADE, front, u, [FLOOR - 0.34, FLOOR - 0.14], [0.0, 0.05]);
    }
    for u in PIERS {
        for (v, top) in [([-1.6, 0.0], FLOOR - 0.02), ([-3.2, -1.6], 42.9)] {
            SITE.cuboid(s, WHITE, [u - 0.38, u + 0.38], [FOOT, top - 0.1], v);
            SITE.cuboid(
                s,
                SHADE,
                [u - 0.43, u + 0.43],
                [top - 0.1, top],
                [v[0] - 0.05, v[1] - 0.01],
            );
        }
        urn(s, SHADE, SITE.p3(u, 42.9, -2.4), 0.7);
    }
}
