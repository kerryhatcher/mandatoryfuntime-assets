//! The boards and windows of the sides and the back, the cornice, the roofs, the chimneys and the turning vents.

use super::*;

/// The edges of the roof, and those of its flat middle.
const OVER: [f32; 4] = [-8.5, 0.6, 9.3, 17.7];
const FLAT: [f32; 4] = [-1.0, 6.5, 3.6, 10.8];
const EDGE: f32 = 61.82;
const PEAK: f32 = 63.62;
const LINE: Ink = C(0xd6d7d3);
const TALL: Sash = Sash {
    panes: [3, 3],
    shutters: false,
    cornice: true,
};

pub fn draw(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let [wl, _, wr, end] = WING;
    let [_, _, lr, low] = LOW;
    clapboards(s, LINE, SITE.facing(v0), [u0 + 1.0, u1 - 1.0], [FLOOR, 60.7], 0.3);
    for (f, line, top) in [
        (SITE.left(u0), [-v1, -v0], 61.35),
        (SITE.right(u1), [v0, v1], 61.35),
        (SITE.left(wl), [-end, -v1], 60.3),
        (SITE.behind(end), [-wr, -wl], 60.3),
        (SITE.right(wr), [low, end], 60.3),
        (SITE.right(lr), [v1, low], 56.6),
        (SITE.behind(low), [-lr, -wr], 56.6),
    ] {
        clapboards(s, LINE, f, line, [FLOOR, top], 0.17);
        slab(s, M(Mat::RedBrick), f, line, [FOOT, FLOOR - 0.2], [0.0, 0.025]);
        slab(s, WHITE, f, line, [FLOOR - 0.2, FLOOR], [0.0, 0.06]);
    }
    // The short return where the wing is narrower than the house.
    slab(
        s,
        M(Mat::RedBrick),
        SITE.behind(v1),
        [-wl, -u0],
        [FOOT, FLOOR - 0.2],
        [0.0, 0.025],
    );
    let left = SITE.left(u0);
    for v in [6.0, 8.3, 11.0, 13.6] {
        window(s, &PAINT, left, [-v, 0.45], [54.2, 56.2], TALL);
    }
    for v in [6.0, 8.1, 9.5, 11.6, 14.0] {
        window(s, &PAINT, left, [-v, 0.45], [58.5, 60.3], TALL);
    }
    let right = SITE.right(u1);
    for v in [6.0, 9.0, 12.0, 15.0] {
        window(s, &PAINT, right, [v, 0.45], [54.2, 56.2], TALL);
        window(s, &PAINT, right, [v, 0.45], [58.5, 60.3], TALL);
    }
    let shut = Sash { shutters: true, ..TALL };
    let side = SITE.left(wl);
    window(s, &PAINT, side, [-19.4, 0.45], [54.2, 56.2], TALL);
    window(s, &PAINT, side, [-20.6, 0.75], [58.2, 59.7], shut);
    let back = SITE.behind(end);
    for (u, y, sash) in [
        (5.8, [54.2, 56.2], TALL),
        (5.6, [58.0, 59.5], shut),
        (2.0, [58.0, 59.5], TALL),
        (-1.2, [58.0, 59.5], TALL),
        (-1.2, [54.2, 56.2], TALL),
    ] {
        window(s, &PAINT, back, [u, 0.45], y, sash);
    }
    leaf(s, back, [2.0, 0.48], [53.06, 55.3], [WHITE, SHADE]);
    // The band between the storeys of the wing.
    for (f, line) in [(side, [-end, -v1]), (back, [-wr, -wl]), (SITE.right(wr), [low, end])] {
        slab(s, WHITE, f, line, [57.0, 57.2], [0.0, 0.1]);
        slab(s, WHITE, f, line, [57.2, 57.26], [0.0, 0.16]);
    }
    let behind = SITE.behind(low);
    for u in [-7.2, -5.6, -4.0] {
        window(s, &PAINT, behind, [u, 0.5], [54.4, 56.0], TALL);
    }
    window(s, &PAINT, SITE.behind(v1), [-5.6, 0.45], [58.5, 60.3], TALL);
    cornice(s);
    roofs(s);
}

fn cornice(s: &mut Scene) {
    let [a, b, c, d] = OVER;
    let [u0, v0, u1, v1] = HOUSE;
    // A bed moulding against the wall, a soffit and the edge.
    for (f, line) in [
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, v1]),
        (SITE.behind(v1), [-u1, -WING[2]]),
    ] {
        slab(s, WHITE, f, line, [61.35, TOP], [0.0, 0.1]);
    }
    SITE.level(s, WHITE, &[[a, b], [c, b], [c, d], [a, d]], TOP, false);
    for (more, y) in [(0.0, [TOP + 0.002, 61.7]), (0.06, [61.7, EDGE - 0.01])] {
        for r in [
            [a - more, b - more, c + more, b + 0.12],
            [a - more, d - 0.12, c + more, d + more],
            [a - more, b + 0.12, a + 0.12, d - 0.12],
            [c - 0.12, b + 0.12, c + more, d - 0.12],
        ] {
            SITE.cuboid(s, WHITE, [r[0], r[2]], y, [r[1], r[3]]);
        }
    }
}

fn roofs(s: &mut Scene) {
    let [a, b, c, d] = OVER;
    SITE.hip(s, ROOF, [a - 0.07, b - 0.07, c + 0.07, d + 0.07], FLAT, [EDGE, PEAK]);
    let [fa, fb, fc, fd] = FLAT;
    SITE.level(
        s,
        C(0xb3b0a5),
        &[[fa, fb], [fc, fb], [fc, fd], [fa, fd]],
        PEAK + 0.02,
        true,
    );
    let [u0, v0, u1, v1] = WING;
    let line = |v: f32| 61.72 - (v - v0) * 0.168;
    let (l, r, end) = (u0 - 0.45, u1 + 0.4, v1 + 0.45);
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [l, line(v0), v0],
            [r, line(v0), v0],
            [r, line(end), end],
            [l, line(end), end],
        ],
    );
    for (f, way) in [(SITE.left(u0), -1.0), (SITE.right(u1), 1.0)] {
        let shape = [
            [v0 * way, 60.28],
            [v0 * way, line(v0) - 0.04],
            [v1 * way, line(v1) - 0.04],
            [v1 * way, 60.28],
        ];
        poly(s, WHITE, f, &shape, 0.0);
    }
    // The ends of the rafters show under the edge.
    for i in 0..14 {
        let u = l + 0.3 + i as f32 * (r - l - 0.6) / 13.0;
        SITE.cuboid(
            s,
            SHADE,
            [u - 0.04, u + 0.04],
            [line(end) - 0.15, line(end) - 0.02],
            [v1, end - 0.03],
        );
    }
    let [u0, v0, u1, v1] = LOW;
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [u0, 57.12, v0],
            [u1 + 0.3, 57.12, v0],
            [u1 + 0.3, 56.66, v1 + 0.35],
            [u0, 56.66, v1 + 0.35],
        ],
    );
    poly(
        s,
        WHITE,
        SITE.right(u1),
        &[[v0, 56.58], [v0, 57.08], [v1, 56.68], [v1, 56.58]],
        0.0,
    );
    for u in [-7.1, 8.4] {
        for v in [6.4, 13.6] {
            SITE.chimney(s, M(Mat::RedBrick), [u, v], [0.32, 0.5], [61.9, 64.2]);
            SITE.cuboid(
                s,
                C(0x6b7074),
                [u - 0.3, u + 0.3],
                [64.215, 64.45],
                [v - 0.45, v + 0.45],
            );
        }
    }
    for ([u, v], foot) in [
        ([1.3, 5.4], 63.2),
        ([-1.9, 8.6], 63.3),
        ([4.5, 8.5], 63.2),
        ([1.3, 12.0], 63.2),
    ] {
        let at = SITE.at(u, v);
        lathe(
            s,
            C(0x3c3f40),
            [at.x, at.y],
            &[
                (foot, 0.22),
                (foot + 0.55, 0.22),
                (foot + 0.6, 0.4),
                (foot + 0.85, 0.4),
                (foot + 0.95, 0.0),
            ],
            12,
            0.0,
        );
    }
    balusters(
        s,
        WHITE,
        &SITE,
        &[
            [DECK[0] + 0.08, DECK[1]],
            [DECK[0] + 0.08, DECK[3] - 0.08],
            [DECK[2] - 0.08, DECK[3] - 0.08],
            [DECK[2] - 0.08, DECK[1]],
        ],
        53.0,
    );
}
