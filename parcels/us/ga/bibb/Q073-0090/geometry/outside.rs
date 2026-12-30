//! The boards, windows and dark front door, the paired brackets, the roofs and the chimneys.

use super::*;

const UP: [f32; 2] = [49.0, 50.8];
const DOWN: [f32; 2] = [43.85, 46.4];
const SASH: Sash = Sash {
    panes: [3, 2],
    shutters: true,
    cornice: true,
};
const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};

pub fn draw(s: &mut Scene) {
    walls(s);
    entrance(s);
    cornice(s);
    roofs(s);
}

fn walls(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    for (f, line, y) in [
        (SITE.facing(v0), [u0, u1], [FLOOR, BEAM + 0.2]),
        (SITE.facing(v0), [u0, u1], [48.35, 51.2]),
        (SITE.left(u0), [-v1, -v0], [43.2, 51.2]),
        (SITE.right(u1), [v0, ROOM[1]], [FLOOR, BEAM + 0.2]),
        (SITE.right(u1), [v0, v1], [49.1, 51.2]),
        (SITE.behind(v1), [-u1, -u0], [48.3, 51.2]),
        (SITE.left(u0), [-REAR[3], -v1], [43.2, 47.3]),
        (SITE.behind(REAR[3]), [-LINK[0], -PANTRY[2]], [43.2, 47.3]),
        (SITE.behind(REAR[3]), [-PANTRY[0], -u0], [43.2, 47.3]),
        (SITE.right(REAR[2]), [ROOM[1], REAR[3]], [43.2, 47.3]),
        (SITE.behind(PANTRY[3]), [-PANTRY[2], -PANTRY[0]], [43.2, 46.9]),
        (SITE.left(LINK[0]), [-WING[3], -LINK[1]], [43.2, 46.9]),
        (SITE.right(WING[2]), [WING[1], WING[3]], [43.2, 47.1]),
        (SITE.behind(WING[3]), [-WING[2], -WING[0]], [43.2, 47.1]),
    ] {
        clapboards(s, LINE, f, line, y, 0.17);
    }
    // Boards at the corners, and brick below.
    for (f, u) in [
        (SITE.facing(v0), [u0, u0 + 0.3]),
        (SITE.facing(v0), [u1 - 0.3, u1]),
        (SITE.left(u0), [-v0 - 0.3, -v0]),
        (SITE.right(u1), [v0, v0 + 0.3]),
        (SITE.left(u0), [-v1, -v1 + 0.3]),
        (SITE.behind(v1), [-u1, -u1 + 0.3]),
        (SITE.behind(v1), [-u0 - 0.3, -u0]),
    ] {
        slab(
            s,
            WHITE,
            f,
            u,
            [if f.at == SITE.behind(v1).at { 48.3 } else { FLOOR }, 51.2],
            [0.0, 0.04],
        );
    }
    for (f, line) in [
        (SITE.left(u0), [-REAR[3], -v0]),
        (SITE.behind(WING[3]), [-WING[2], -WING[0]]),
        (SITE.right(WING[2]), [WING[1], WING[3]]),
        (SITE.left(WING[0]), [-WING[3], -LINK[1]]),
        (SITE.behind(PANTRY[3]), [-PANTRY[2], -PANTRY[0]]),
        (SITE.right(REAR[2]), [ROOM[1], REAR[3]]),
    ] {
        slab(s, BRICK, f, line, [FOOT, 43.2], [0.0, 0.025]);
    }
    let front = SITE.facing(v0);
    for u in [-7.1, -4.4, DOOR, 1.6, 4.15] {
        window(s, &PAINT, front, [u, 0.5], UP, SASH);
        if u != DOOR {
            window(s, &PAINT, front, [u, 0.5], DOWN, SASH);
        }
    }
    for v in [4.2, 7.6, 10.2, 13.1] {
        window(s, &PAINT, SITE.left(u0), [-v, 0.5], UP, SASH);
        window(s, &PAINT, SITE.left(u0), [-v, 0.5], DOWN, SASH);
        window(s, &PAINT, SITE.right(u1), [v, 0.5], UP, SASH);
        if v < 11.0 {
            window(s, &PAINT, SITE.right(u1), [v, 0.5], DOWN, SASH);
        }
    }
    let back = SITE.behind(v1);
    for u in [-3.8, -0.4, 3.4, 7.0] {
        window(s, &PAINT, back, [u, 0.46], [49.2, 50.8], PLAIN);
    }
    // The back door, in the corner between the low rooms and the wing.
    let f = SITE.behind(REAR[3]);
    slab(s, WHITE, f, [-2.4, -0.2], [43.4, 46.7], [0.0, 0.05]);
    leaf(s, f, [-1.3, 0.48], [43.5, 45.75], [C(0x4a4f4c), C(0x363b38)]);
    window(s, &PAINT, f, [-4.2, 0.42], [44.6, 46.3], PLAIN);
    window(s, &PAINT, SITE.behind(PANTRY[3]), [3.0, 0.42], [44.6, 46.2], PLAIN);
    window(
        s,
        &PAINT,
        SITE.behind(PANTRY[3]),
        [5.4, 0.42],
        [45.4, 46.2],
        Sash { panes: [2, 1], ..PLAIN },
    );
    window(s, &PAINT, SITE.right(REAR[2]), [14.9, 0.5], [44.2, 46.2], SASH);
    window(s, &PAINT, SITE.facing(ROOM[1]), [8.8, 0.4], [44.4, 46.4], PLAIN);
    // The cottage at the end of the wing.
    window(
        s,
        &PAINT,
        SITE.behind(WING[3]),
        [-8.3, 0.52],
        [44.2, 46.0],
        Sash { cornice: false, ..SASH },
    );
    let side = SITE.left(WING[0]);
    window(s, &PAINT, side, [-30.4, 0.46], [44.2, 46.0], PLAIN);
    window(s, &PAINT, side, [-24.4, 0.46], [44.2, 46.0], PLAIN);
    window(s, &PAINT, side, [-20.2, 0.46], [44.2, 46.0], PLAIN);
    for v in [24.6, 27.4, 30.2] {
        window(s, &PAINT, SITE.right(WING[2]), [v, 0.46], [44.2, 46.0], PLAIN);
    }
    slab(s, WHITE, side, [-28.1, -26.9], [43.35, 45.85], [0.0, 0.05]);
    leaf(s, side, [-27.5, 0.44], [43.4, 45.65], [C(0x4a4f4c), C(0x363b38)]);
}

/// Two carved doors between narrow lights in a dark frame, under a heavy flat hood.
fn entrance(s: &mut Scene) {
    let (wood, dark) = (C(0x3b2519), C(0x2a190f));
    let f = SITE.facing(HOUSE[1]);
    let u = |at: f32| DOOR + at;
    slab(s, dark, f, [u(-1.2), u(1.2)], [FLOOR, 46.6], [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            wood,
            f,
            [u(way * 1.12 - 0.13), u(way * 1.12 + 0.13)],
            [FLOOR, 46.55],
            [0.05, 0.17],
        );
        slab(
            s,
            wood,
            f,
            [u(way * 1.12 - 0.18), u(way * 1.12 + 0.18)],
            [FLOOR, FLOOR + 0.32],
            [0.05, 0.21],
        );
        slab(
            s,
            wood,
            f,
            [u(way * 1.12 - 0.18), u(way * 1.12 + 0.18)],
            [46.3, 46.4],
            [0.05, 0.21],
        );
        panel(
            s,
            M(Mat::Glass),
            f,
            [u(way * 0.8 - 0.12), u(way * 0.8 + 0.12)],
            [FLOOR + 0.7, 46.1],
            0.056,
        );
        slab(
            s,
            wood,
            f,
            [u(way * 0.8 - 0.12), u(way * 0.8 + 0.12)],
            [44.9, 44.98],
            [0.05, 0.07],
        );
        // The leaves have a tall round-headed panel over a small square one.
        let at = u(way * 0.31);
        slab(s, wood, f, [at - 0.29, at + 0.29], [FLOOR + 0.02, 45.7], [0.05, 0.08]);
        let mut shape = arch(at, 0.17, 45.3, 0.17, 6);
        shape.extend([[at + 0.17, 44.6], [at - 0.17, 44.6]]);
        poly(s, dark, f, &shape, 0.086);
        slab(s, dark, f, [at - 0.17, at + 0.17], [43.85, 44.25], [0.08, 0.086]);
        for y in [44.85, 45.12, 45.36] {
            disc(s, C(0x5a3a28), f, [at, y], 0.075, 0.092);
        }
        disc(s, C(0x5a3a28), f, [at, 44.05], 0.11, 0.092);
        let lamp = f.p(u(way * 1.75), 45.6, 0.2);
        lantern(s, lamp, 46.1);
    }
    slab(s, M(Mat::Metal), f, [u(0.03), u(0.08)], [44.5, 44.62], [0.08, 0.12]);
    panel(s, M(Mat::Glass), f, [u(-0.58), u(0.58)], [45.8, 46.15], 0.056);
    slab(s, wood, f, [u(-1.3), u(1.3)], [46.55, 46.85], [0.0, 0.22]);
    slab(s, wood, f, [u(-1.4), u(1.4)], [46.85, 46.95], [0.0, 0.32]);
    slab(s, dark, f, [u(-1.52), u(1.52)], [46.95, 47.05], [0.0, 0.42]);
}

/// A plain band under the eaves, and brackets in pairs that seem to hold them up.
fn cornice(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let line = [[u0, v1], [u0, v0], [u1, v0], [u1, v1], [u0, v1], [u0, v0]];
    for w in line.windows(3).take(4) {
        let ([a, b], (f, half)) = ([w[0], w[1]], SITE.between(w[0], w[1]));
        let long = (Vec2::from(a) - Vec2::from(b)).length();
        slab(s, WHITE, f, [-half, half], [51.2, EAVES - 0.1], [0.0, 0.06]);
        slab(s, SHADE, f, [-half - 0.1, half + 0.1], [51.14, 51.2], [0.0, 0.1]);
        let count = (long / 2.6).round() as usize;
        for i in 0..=count {
            let at = -half + 0.3 + i as f32 * (long - 0.6) / count as f32;
            for u in [at - 0.15, at + 0.15] {
                let side = Face::new(f.p(u, 0.0, 0.06), f.right);
                let shape = [
                    [0.0, 51.28],
                    [-0.1, 51.3],
                    [-0.16, 51.5],
                    [-0.42, 51.62],
                    [-0.62, 51.72],
                    [-0.66, 51.84],
                    [0.0, 51.84],
                ];
                prism(s, WHITE, side, &shape, [-0.055, 0.055]);
                prism(
                    s,
                    WHITE,
                    Face {
                        right: -side.right,
                        out: -side.out,
                        ..side
                    },
                    &shape.map(|[u, v]| [-u, v]),
                    [-0.055, 0.055],
                );
            }
        }
    }
}

fn roofs(s: &mut Scene) {
    let slate = C(0x7a7a7c);
    let [u0, v0, u1, v1] = HOUSE;
    let edge = [u0 - 0.85, v0 - 0.85, u1 + 0.85, v1 + 0.85];
    SITE.cuboid(s, WHITE, [edge[0], edge[2]], [EAVES - 0.11, EAVES], [edge[1], edge[3]]);
    SITE.hip(s, slate, edge, [-4.1, 7.7, 1.0, 9.5], [EAVES + 0.02, 54.6]);
    SITE.cuboid(s, C(0xd9d7d0), [-4.0, 0.9], [54.6, 54.68], [7.8, 9.4]);
    let slopes: [[[f32; 3]; 4]; 4] = [
        [
            [ROOM[0], 49.2, 12.0],
            [ROOM[2] + 0.35, 48.35, 12.0],
            [ROOM[2] + 0.35, 48.35, 14.6],
            [ROOM[0], 49.2, 14.6],
        ],
        [
            [u0 - 0.35, 48.25, v1],
            [REAR[2] + 0.35, 48.25, v1],
            [REAR[2] + 0.35, 47.45, REAR[3] + 0.35],
            [u0 - 0.35, 47.45, REAR[3] + 0.35],
        ],
        [
            [PANTRY[0] - 0.25, 47.4, REAR[3]],
            [PANTRY[2] + 0.25, 47.4, REAR[3]],
            [PANTRY[2] + 0.25, 47.05, PANTRY[3] + 0.25],
            [PANTRY[0] - 0.25, 47.05, PANTRY[3] + 0.25],
        ],
        [
            [LINK[0] - 0.25, 47.1, REAR[3]],
            [LINK[2] + 0.25, 47.1, REAR[3]],
            [LINK[2] + 0.25, 47.12, LINK[3]],
            [LINK[0] - 0.25, 47.12, LINK[3]],
        ],
    ];
    for corners in slopes {
        SITE.slope(s, [slate, WHITE], &corners);
    }
    // The walls that close the ends of the low roofs.
    let ends: [(Face, [[f32; 2]; 4]); 4] = [
        (
            SITE.left(u0),
            [[-v1, 47.3], [-v1, 48.19], [-REAR[3], 47.48], [-REAR[3], 47.3]],
        ),
        (
            SITE.right(REAR[2]),
            [[v1, 47.3], [v1, 48.28], [REAR[3], 47.48], [REAR[3], 47.3]],
        ),
        (
            SITE.facing(ROOM[1]),
            [[ROOM[0], 48.2], [ROOM[0], 49.14], [ROOM[2], 48.36], [ROOM[2], 48.2]],
        ),
        (
            SITE.behind(ROOM[3]),
            [[-ROOM[0], 48.2], [-ROOM[0], 49.14], [-ROOM[2], 48.36], [-ROOM[2], 48.2]],
        ),
    ];
    for (f, shape) in ends {
        poly(s, WHITE, f, &shape, 0.004);
    }
    SITE.gable(
        s,
        [slate, WHITE, WHITE],
        [WING[0] - 0.4, WING[1] - 0.4, WING[2] + 0.4, WING[3] + 0.4],
        true,
        [47.2, 48.55],
        0.4,
    );
    let f = SITE.behind(WING[3]);
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [-8.3 + way * 3.1, 47.12],
            [-8.3, 48.44],
            0.17,
            [0.36, 0.42],
        );
    }
    for [u, v] in [[-7.6, 5.4], [-7.6, 11.1], [4.7, 5.8], [4.7, 11.3]] {
        SITE.chimney(s, BRICK, [u, v], [0.34, 0.55], [52.0, 55.6]);
    }
    SITE.chimney(s, BRICK, [8.3, 25.6], [0.3, 0.3], [48.2, 49.9]);
}
