//! The mural on the wall to the car park: a nurse and an old lady before the skyline, in a ring with the words CARE WORK
//! BUILDS COMMUNITY. The figures are simplified.

use std::f32::consts::PI;

use super::*;

const LEFT: f32 = 0.35;
const SIZE: [f32; 2] = [4.9, 4.1];
const FOOT_AT: f32 = 3.95;
const LILAC: Ink = C(0x9a8dbb);
const VIOLET: Ink = C(0x74689a);
const ORANGE: Ink = C(0xcf923f);
const SAND: Ink = C(0xd9b877);
const NAVY: Ink = C(0x1b1e28);
const SKIN: Ink = C(0x7d5139);

pub fn draw(s: &mut Scene) {
    let [w, h] = SIZE;
    // From here on the middle of the ring is nought.
    let f = SITE.right(WIDE).moved(LEFT + w / 2.0, FOOT_AT + 2.2, 0.0);
    let (left, right, low, high) = (-w / 2.0, w / 2.0, -2.2, h - 2.2);
    let split = -0.05;
    slab(s, LILAC, f, [left, right], [split, high], [0.0, 0.006]);
    slab(s, SAND, f, [left, right], [low, split], [0.0, 0.006]);
    // Rows of tall triangles behind the ring.
    let step = w / 8.0;
    for (row, (y, tall, ink)) in [
        (split, 0.95, VIOLET),
        (split + 0.95, 0.9, VIOLET),
        (low, 1.05, ORANGE),
        (low + 1.05, 1.05, ORANGE),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..8 {
            let u = left + step * (i as f32 + 0.5);
            let (a, b) = (u - step * 0.48, u + step * 0.48);
            let (base, tip) = if row >= 2 && i % 2 == 0 {
                (y + tall, y + 0.04)
            } else {
                (y, y + tall - 0.04)
            };
            poly(s, ink, f, &[[a, base], [b, base], [u, tip]], 0.009);
        }
    }
    // The border of short dark strokes.
    for i in 0..34 {
        let u = left + 0.28 + (w - 0.56) * i as f32 / 33.0;
        for y in [low + 0.12, high - 0.3] {
            slab(s, NAVY, f, [u - 0.04, u + 0.04], [y, y + 0.18], [0.006, 0.012]);
        }
    }
    for i in 0..19 {
        let y = low + 0.5 + (h - 1.0) * i as f32 / 18.0;
        for u in [left + 0.16, right - 0.16] {
            slab(s, NAVY, f, [u - 0.08, u + 0.08], [y - 0.055, y + 0.055], [0.006, 0.012]);
        }
    }
    // The ring: sky, sun, skyline and grass.
    let r = 1.62;
    disc(s, C(0x7fb2d2), f, [0.0, 0.0], r, 0.014);
    disc(s, C(0xdcbf3a), f, [0.05, 0.05], 1.05, 0.016);
    let grass: Vec<_> = circle(0.0, 0.0, r, PI + 0.46, 2.0 * PI - 0.46, 16);
    let town: Vec<_> = circle(0.0, 0.0, r, PI + 0.02, 2.0 * PI - 0.02, 16);
    poly(s, NAVY, f, &town, 0.018);
    for (u, half, top) in [
        (-1.32, 0.05, 0.45),
        (-1.1, 0.12, 0.2),
        (-0.82, 0.05, 0.62),
        (-0.6, 0.14, 0.35),
        (0.12, 0.2, 0.78),
        (0.62, 0.17, 0.6),
        (0.98, 0.04, 0.5),
        (1.2, 0.1, 0.25),
        (1.4, 0.07, 0.12),
    ] {
        slab(s, NAVY, f, [u - half, u + half], [-0.02, top], [0.0, 0.018]);
    }
    poly(s, C(0x3f7a40), f, &grass, 0.02);
    for (u, y) in [
        (-1.0, -0.75),
        (-0.98, -1.0),
        (-1.08, -0.5),
        (1.0, -0.6),
        (1.05, -0.85),
        (0.92, -0.38),
    ] {
        disc(s, C(0xdccf72), f, [u, y], 0.15, 0.022);
    }
    nurse(s, f.moved(-0.42, 0.0, 0.0));
    lady(s, f.moved(0.4, 0.0, 0.0));
    // The words, those over the picture along the ring.
    let word: Vec<char> = "CARE WORK".chars().collect();
    for (i, c) in word.iter().enumerate() {
        let a = PI / 2.0 + (4.0 - i as f32) * 0.235;
        let (sin, cos) = a.sin_cos();
        let up = f.right * cos + Vec3::Y * sin;
        s.letters_along(
            Mat::Charcoal,
            &c.to_string(),
            f.p(1.33 * cos, 1.33 * sin, 0.022),
            (f.right * sin - Vec3::Y * cos, up),
            f.out,
            0.046,
        );
    }
    slab(s, SAND, f, [-1.75, 1.75], [-1.86, -1.5], [0.006, 0.024]);
    s.letters(
        Mat::Charcoal,
        "BUILDS COMMUNITY",
        f.p(0.0, -1.68, 0.028),
        f.right,
        f.out,
        0.035,
    );
}

/// She has dark hair and a blue smock, and her arms are crossed.
fn nurse(s: &mut Scene, f: Face) {
    let blue = C(0x2f6fae);
    poly(
        s,
        C(0x3a2320),
        f,
        &[
            [-0.3, 0.2],
            [0.3, 0.2],
            [0.33, 0.75],
            [0.2, 1.02],
            [0.0, 1.1],
            [-0.2, 1.02],
            [-0.33, 0.75],
        ],
        0.024,
    );
    poly(
        s,
        blue,
        f,
        &[
            [-0.38, -1.42],
            [0.36, -1.42],
            [0.34, -0.4],
            [0.46, 0.12],
            [0.16, 0.3],
            [-0.16, 0.3],
            [-0.5, 0.12],
            [-0.42, -0.5],
        ],
        0.026,
    );
    poly(
        s,
        SKIN,
        f,
        &[[-0.12, 0.3], [0.0, 0.05], [0.12, 0.3], [0.09, 0.45], [-0.09, 0.45]],
        0.028,
    );
    disc(s, SKIN, f, [0.0, 0.64], 0.21, 0.03);
    poly(
        s,
        SKIN,
        f,
        &[[-0.13, 0.42], [0.13, 0.42], [0.2, 0.62], [-0.2, 0.62]],
        0.031,
    );
    for side in [-1.0, 1.0] {
        ring(s, NAVY, f, [side * 0.085, 0.66], 0.05, 0.065, [0.0, 0.034]);
        bar(
            s,
            SKIN,
            f,
            [side * 0.45, -0.25],
            [-side * 0.25, -0.62],
            0.15,
            [0.0, 0.03 + 0.002 * side],
        );
    }
    slab(s, C(0x5b2d28), f, [-0.06, 0.06], [0.5, 0.525], [0.0, 0.034]);
}

/// She has white hair and a dress of many small marks.
fn lady(s: &mut Scene, f: Face) {
    let dress = C(0x45607c);
    disc(s, C(0xcfcfcd), f, [0.0, 0.36], 0.28, 0.032);
    poly(
        s,
        dress,
        f,
        &[
            [-0.42, -1.4],
            [0.5, -1.4],
            [0.46, -0.6],
            [0.34, -0.06],
            [0.12, 0.06],
            [-0.12, 0.06],
            [-0.34, -0.06],
            [-0.44, -0.6],
        ],
        0.034,
    );
    for i in 0..26 {
        let (u, y) = (-0.34 + 0.115 * (i % 7) as f32, -1.3 + 0.045 * i as f32);
        slab(
            s,
            if i % 3 == 0 { C(0x20283a) } else { C(0xa9bccb) },
            f,
            [u - 0.03, u + 0.03],
            [y - 0.02, y + 0.03],
            [0.0, 0.036],
        );
    }
    poly(
        s,
        SKIN,
        f,
        &[[-0.1, 0.06], [0.0, -0.14], [0.1, 0.06], [0.08, 0.18], [-0.08, 0.18]],
        0.0365,
    );
    disc(s, SKIN, f, [0.0, 0.3], 0.19, 0.038);
    slab(s, C(0xe0ddd4), f, [-0.07, 0.07], [0.195, 0.23], [0.0, 0.041]);
    for u in [-0.075, 0.075] {
        disc(s, NAVY, f, [u, 0.335], 0.022, 0.041);
    }
    for side in [-1.0, 1.0] {
        bar(
            s,
            SKIN,
            f,
            [side * 0.36, -0.85],
            [side * 0.06, -1.2],
            0.12,
            [0.0, 0.039],
        );
    }
}
