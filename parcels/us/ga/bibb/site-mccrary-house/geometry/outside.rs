//! The boards, the tall windows, the doorway, the cornice with dentils and pairs of brackets, the roofs and the chimneys.

use super::*;

const FLAT: [f32; 4] = [-2.95, 6.35, 4.05, 11.0];
const PEAK: f32 = 12.42;
/// The edges of the main roof.
const OVER: [f32; 4] = [-6.65, 2.65, 7.85, 14.7];
/// The ridge of the wing: how far across, and its height.
const RIDGE: [f32; 2] = [4.55, 11.5];

/// Windows that come down to the floor, with nine panes below and six above.
const LONG: Sash = Sash {
    panes: [3, 4],
    shutters: false,
    cornice: true,
};
const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: true,
};

pub fn draw(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let (side, end) = (STRIP[2], STRIP[3]);
    for (f, line, low) in [
        (SITE.facing(v0), [u0, u1], FLOOR),
        (SITE.left(u0), [-v1, -v0], FLOOR),
        (SITE.behind(v1), [-WING[0], -u0], FLOOR),
        (SITE.right(u1), [v0, STRIP[1]], FLOOR),
        (SITE.right(side), [STRIP[1], end], FLOOR),
        (SITE.left(WING[0]), [-end, -v1], FLOOR),
        (SITE.behind(end), [-side, -WING[0]], FLOOR),
    ] {
        clapboards(s, LINE, f, line, [low, 7.9], 0.17);
    }
    // Brick up to the floor where no porch hides it.
    for (f, line) in [
        (SITE.right(side), [STRIP[1], end]),
        (SITE.left(WING[0]), [-end, -DECKS[2][3]]),
    ] {
        slab(s, M(Mat::RedBrick), f, line, [FOOT, FLOOR - 0.12], [0.0, 0.02]);
        slab(s, SHADE, f, line, [FLOOR - 0.12, FLOOR], [0.0, 0.05]);
    }
    let front = SITE.facing(v0);
    for u in [-4.8, -2.3, 3.1, 5.4] {
        window(s, &PAINT, front, [u, 0.46], [FLOOR + 0.12, 6.75], LONG);
    }
    for v in [-5.0, -8.2, -11.6] {
        window(s, &PAINT, SITE.left(u0), [v, 0.46], [FLOOR + 0.12, 6.75], LONG);
    }
    window(s, &PAINT, SITE.right(u1), [6.6, 0.46], [FLOOR + 0.12, 6.75], LONG);
    let back = SITE.behind(v1);
    for u in [-0.4, 4.6] {
        window(s, &PAINT, back, [u, 0.46], [FLOOR + 0.9, 6.7], PLAIN);
    }
    leaf(s, back, [2.2, 0.45], [FLOOR, 6.4], [C(0xdedacf), C(0xc6c1b5)]);
    for v in [11.6, 15.0] {
        window(s, &PAINT, SITE.right(side), [v, 0.46], [FLOOR + 0.9, 6.7], PLAIN);
    }
    let rear = SITE.behind(end);
    leaf(s, rear, [-6.4, 0.45], [FLOOR, 6.35], [C(0xdedacf), C(0xc6c1b5)]);
    window(
        s,
        &PAINT,
        rear,
        [-4.4, 0.75],
        [FLOOR + 0.9, 6.6],
        Sash {
            panes: [4, 2],
            shutters: false,
            cornice: true,
        },
    );
    window(
        s,
        &PAINT,
        rear,
        [-RIDGE[0], 0.4],
        [9.0, 10.1],
        Sash {
            panes: [2, 2],
            shutters: false,
            cornice: true,
        },
    );
    doorway(s, front);
    cornice(s);
    roofs(s);
    // The terrace over the low part behind.
    let [a, b, c, d] = TERRACE;
    SITE.level(
        s,
        M(Mat::RedPaver),
        &[[a, b], [c, b], [c, d], [a, d]],
        FLOOR + 0.01,
        true,
    );
    for (p, q) in [
        ([a + 0.08, b], [a + 0.08, d - 0.08]),
        ([a + 0.08, d - 0.08], [c - 0.08, d - 0.08]),
        ([c - 0.08, d - 0.08], [c - 0.08, b]),
    ] {
        balusters(s, WHITE, &SITE, &[p, q], FLOOR);
    }
    let low = SITE.behind(d);
    slab(s, WHITE, low, [-6.6, -3.4], [0.2, 2.9], [0.0, 0.04]);
    for i in 0..5 {
        slab(
            s,
            SHADE,
            low,
            [-6.5, -3.5],
            [0.25 + i as f32 * 0.52, 0.72 + i as f32 * 0.52],
            [0.04, 0.055],
        );
    }
}

/// The door, with a coloured pane over it, between flat pilasters with a straight cornice on brackets.
fn doorway(s: &mut Scene, f: Face) {
    slab(s, WHITE, f, [MIDDLE - 0.82, MIDDLE + 0.82], [FLOOR, 6.72], [0.0, 0.06]);
    leaf(
        s,
        f.moved(0.0, 0.0, 0.06),
        [MIDDLE, 0.5],
        [FLOOR, 6.25],
        [C(0x3f3027), C(0x2d221b)],
    );
    for u in [MIDDLE - 0.22, MIDDLE + 0.22] {
        panel(s, M(Mat::LitWindow), f, [u - 0.15, u + 0.15], [5.3, 6.1], 0.13);
    }
    for (i, paint) in [C(0x9c3b34), C(0xc99b3d), C(0x9c3b34)].into_iter().enumerate() {
        let u = MIDDLE - 0.33 + i as f32 * 0.33;
        panel(s, paint, f, [u - 0.15, u + 0.15], [6.32, 6.55], 0.07);
    }
    for u in [MIDDLE - 0.68, MIDDLE + 0.68] {
        slab(s, WHITE, f, [u - 0.12, u + 0.12], [FLOOR, 6.6], [0.06, 0.11]);
        slab(s, SHADE, f, [u - 0.06, u + 0.06], [FLOOR + 0.35, 6.1], [0.11, 0.116]);
        slab(s, WHITE, f, [u - 0.07, u + 0.07], [6.38, 6.72], [0.11, 0.26]);
    }
    slab(s, WHITE, f, [MIDDLE - 0.95, MIDDLE + 0.95], [6.72, 6.84], [0.0, 0.32]);
    lantern(s, f.p(MIDDLE + 1.25, 5.95, 0.16), 6.4);
}

/// The band of wall over the porch roof, its dentils and brackets, and the gutter.
fn cornice(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    for (f, line) in [
        (SITE.facing(v0), [u0, u1]),
        (SITE.left(u0), [-v1, -v0]),
        (SITE.behind(v1), [-WING[0], -u0]),
        (SITE.right(u1), [v0, STRIP[1]]),
        (SITE.right(STRIP[2]), [STRIP[1], WING[3]]),
        (SITE.left(WING[0]), [-WING[3], -v1]),
    ] {
        slab(s, SHADE, f, line, [8.0, 8.06], [0.0, 0.05]);
        let long = line[1] - line[0];
        for i in 0..(long / 0.22) as usize {
            let u = line[0] + 0.11 + i as f32 * 0.22;
            slab(s, WHITE, f, [u - 0.05, u + 0.05], [8.28, 8.44], [0.0, 0.07]);
        }
        let pairs = ((long / 2.6).round() as usize).max(1);
        for i in 0..=pairs {
            let u = line[0] + 0.3 + (long - 0.6) * i as f32 / pairs as f32;
            for x in [u - 0.13, u + 0.13] {
                slab(s, WHITE, f, [x - 0.05, x + 0.05], [8.12, 8.44], [0.07, 0.34]);
            }
        }
    }
    let [a, b, c, d] = OVER;
    for [a, b, c, d] in [
        [a, b, c, b + 0.1],
        [a, b + 0.1, a + 0.1, d],
        [a + 0.1, d - 0.1, WING[0] - 0.45, d],
        [c - 0.1, b + 0.1, c, WING[3] + 0.4],
    ] {
        SITE.cuboid(s, WHITE, [a, c], [8.41, 8.53], [b, d]);
    }
    SITE.level(s, WHITE, &[[a, b], [c, b], [c, d], [a, d]], 8.445, false);
}

fn roofs(s: &mut Scene) {
    SITE.hip(s, ROOF, OVER, FLAT, [EAVES, PEAK]);
    let [a, b, c, d] = FLAT;
    for [a, b, c, d] in [
        [a, b, c, b + 0.12],
        [a, d - 0.12, c, d],
        [a, b + 0.12, a + 0.12, d - 0.12],
        [c - 0.12, b + 0.12, c, d - 0.12],
    ] {
        SITE.cuboid(s, WHITE, [a, c], [PEAK, PEAK + 0.14], [b, d]);
    }
    // The wing behind, whose ridge runs in under the back slope of the main roof.
    let ([ru, ry], near, end) = (RIDGE, 9.5, WING[3] + 0.4);
    let (l, r) = (WING[0] - 0.45, OVER[2]);
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[[l, EAVES, near], [l, EAVES, end], [ru, ry, end], [ru, ry, near]],
    );
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[[ru, ry, near], [ru, ry, end], [r, EAVES, end], [r, EAVES, near]],
    );
    let f = SITE.behind(WING[3]);
    let rise = |u: f32| if u < ru { EAVES + (ry - EAVES) * (u - l) / (ru - l) } else { ry - (ry - EAVES) * (u - ru) / (r - ru) } - 0.06;
    let (u0, u1) = (WING[0], STRIP[2]);
    poly(
        s,
        WHITE,
        f,
        &[
            [-u1, 8.45],
            [-u1, rise(u1)],
            [-ru, rise(ru)],
            [-u0, rise(u0)],
            [-u0, 8.45],
        ],
        0.0,
    );
    for i in 1..17 {
        let y = 8.5 + i as f32 * 0.17;
        let t = (y + 0.06 - EAVES) / (ry - EAVES);
        let (a, b) = (-(r - (r - ru) * t).min(u1), -(l + (ru - l) * t).max(u0));
        slab(s, LINE, f, [a, b], [y - 0.012, y], [0.0, 0.012]);
    }
    for (a, b) in [([-r, EAVES], [-ru, ry]), ([-ru, ry], [-l, EAVES])] {
        bar(s, WHITE, f, [a[0], a[1] - 0.13], [b[0], b[1] - 0.13], 0.2, [0.32, 0.39]);
    }
    // The left chimney has lost its head since the photos.
    SITE.chimney(s, M(Mat::RedBrick), [4.4, 9.4], [0.45, 0.33], [10.8, 13.85]);
    SITE.cuboid(s, M(Mat::RedBrick), [-4.3, -3.5], [10.4, 12.85], [8.65, 9.25]);
    SITE.cuboid(s, DARK, [-4.15, -3.65], [12.85, 12.86], [8.78, 9.12]);
}
