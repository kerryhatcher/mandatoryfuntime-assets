//! The steep slopes of fish-scale shingles, the low roof over them, the dormers, and the chimneys.

use super::*;

/// The front slope, the ridge and the back slope, each as `[v, y]`.
const FRONT: [[f32; 2]; 2] = [[0.12, 12.96], [1.15, 16.75]];
const RIDGE: [f32; 2] = [6.5, 17.58];
const REAR: [[f32; 2]; 2] = [[11.5, 16.78], [12.45, 13.44]];
const SLATE: Ink = C(0x777b70);
const DARK: Ink = C(0x666a5f);
const HALF: f32 = 0.62;
/// From where to where the rooms upstairs at 945 go, inside the steep slopes.
pub const UPSTAIRS: [f32; 2] = [1.25, 11.3];

pub fn draw(s: &mut Scene) {
    let (l, r) = (HOUSE[0] - 0.12, HOUSE[2] + 0.12);
    for [a, b] in [FRONT, REAR] {
        SITE.slope(
            s,
            [SLATE, WHITE],
            &[[l, a[1], a[0]], [r, a[1], a[0]], [r, b[1], b[0]], [l, b[1], b[0]]],
        );
    }
    scales(s, FRONT);
    scales(s, [REAR[1], REAR[0]]);
    // The tops of the four houses have been covered at different times, in two greys.
    for i in 0..4 {
        let paint = if i % 2 == 0 { C(0x55575a) } else { C(0xb9bab4) };
        let edge = |k: usize| {
            HOUSE[0]
                + k as f32 * 3.0 * BAY
                + if k == 0 {
                    -0.2
                } else if k == 4 {
                    0.2
                } else {
                    0.0
                }
        };
        let (a, b) = (edge(i), edge(i + 1));
        for ([v0, y0], [v1, y1]) in [([FRONT[1][0] - 0.12, 16.77], RIDGE), (RIDGE, [REAR[0][0] + 0.12, 16.8])] {
            SITE.slope(s, [paint, WHITE], &[[a, y0, v0], [b, y0, v0], [b, y1, v1], [a, y1, v1]]);
        }
    }
    ends(s);
    for i in 0..BAYS {
        let round = (3..9).contains(&i);
        dormer(
            s,
            SITE.facing(FRONT[0][0]),
            bay(i),
            if round { Cap::Round } else { Cap::Point },
        );
        dormer(s, SITE.behind(REAR[1][0]), -bay(i), Cap::Flat);
    }
    // Low part behind.
    let (near, far) = (12.4, LOW[3] + 0.3);
    SITE.slope(
        s,
        [C(0x7c8683), WHITE],
        &[[l, 13.3, near], [r, 13.3, near], [r, 12.6, far], [l, 12.6, far]],
    );
    SITE.cuboid(s, WHITE, [l, r], [12.47, 12.58], [far - 0.1, far]);
    for (f, way) in [(SITE.left(LOW[0]), -1.0), (SITE.right(LOW[2]), 1.0)] {
        poly(
            s,
            WALL,
            f,
            &[
                [12.3 * way, 12.4],
                [LOW[3] * way, 12.4],
                [LOW[3] * way, 12.63],
                [12.3 * way, 13.3],
            ],
            0.0,
        );
    }
    for (u, v) in [(-9.2, 3.2), (-9.2, 8.9), (5.3, 3.2), (5.3, 8.9)] {
        SITE.chimney(s, M(Mat::RedBrick), [u, v], [0.36, 0.55], [16.7, 18.3]);
    }
    for i in 0..4 {
        let u = HOUSE[0] + (i as f32 + 0.5) * 3.0 * BAY;
        SITE.cuboid(s, M(Mat::RedBrick), [u - 0.4, u + 0.4], [17.2, 17.9], [5.1, 5.6]);
    }
}

/// Rows of round-ended shingles on a steep slope, from its foot to its head.
fn scales(s: &mut Scene, [[v0, y0], [v1, y1]]: [[f32; 2]; 2]) {
    let (rows, wide) = (14, 0.3);
    let out = SITE.turned(Vec2::new(0.0, if v0 < v1 { -1.0 } else { 1.0 })) * 0.02;
    let count = ((HOUSE[2] - HOUSE[0]) / wide) as usize;
    for row in 0..rows {
        for k in 0..count {
            let u = HOUSE[0] + wide * (k as f32 + if row % 2 == 0 { 0.5 } else { 1.0 });
            if u > HOUSE[2] - 0.15 || (0..BAYS).any(|i| (bay(i) - u).abs() < HALF + 0.14) {
                continue;
            }
            let at = |x: f32, t: f32| {
                let t = (row as f32 + t) / rows as f32;
                SITE.p3(u + x * wide, y0 + (y1 - y0) * t, v0 + (v1 - v0) * t) + out
            };
            let corners = [
                at(-0.42, 0.75),
                at(-0.36, 0.35),
                at(-0.17, 0.12),
                at(0.17, 0.12),
                at(0.36, 0.35),
                at(0.42, 0.75),
            ];
            sheet3(
                s,
                if (k + row) % 3 == 0 { C(0x6f7368) } else { DARK },
                &corners,
                corners[0] + out * 400.0,
            );
        }
    }
}

/// The boarded ends, up to the line of the roof, each with a round vent.
fn ends(s: &mut Scene) {
    let line = [
        [FRONT[0][0] + 0.18, 12.88],
        [FRONT[0][0] + 0.18, 13.0],
        FRONT[1],
        RIDGE,
        REAR[0],
        [REAR[1][0] - 0.15, 13.5],
        [REAR[1][0] - 0.15, 12.88],
    ];
    for (f, way) in [(SITE.left(HOUSE[0]), -1.0), (SITE.right(HOUSE[2]), 1.0)] {
        // Upstairs at 945 the wall comes with the rooms, up to under the flat roof.
        let ([near, far], top) = (UPSTAIRS, 16.1);
        if way < 0.0 {
            let front = vec![line[0], line[1], line[2], [near, 16.76], [near, 12.88]];
            let over = vec![[near, top], [near, 16.76], line[3], [far, 16.8], [far, top]];
            let back = vec![[far, 12.88], [far, 16.8], line[4], line[5], line[6]];
            for part in [front, over, back] {
                poly(s, WALL, f, &part.iter().map(|[v, y]| [-v, *y]).collect::<Vec<_>>(), 0.0);
            }
        } else {
            poly(s, WALL, f, &line, 0.0);
        }
        for i in 1..27 {
            let y = EAVES + i as f32 * 0.16;
            let (a, b) = if y < 16.7 {
                let t = (y - FRONT[0][1]) / (FRONT[1][1] - FRONT[0][1]);
                let k = ((y - REAR[1][1]) / (REAR[0][1] - REAR[1][1])).max(0.0);
                (
                    (FRONT[0][0] + (FRONT[1][0] - FRONT[0][0]) * t).max(HOUSE[1]),
                    (REAR[1][0] + (REAR[0][0] - REAR[1][0]) * k).min(HOUSE[3]),
                )
            } else {
                let t = (y - 16.75) / (RIDGE[1] - 16.75);
                (
                    FRONT[1][0] + (RIDGE[0] - FRONT[1][0]) * t,
                    REAR[0][0] + (RIDGE[0] - REAR[0][0]) * t,
                )
            };
            let pieces = if way < 0.0 && y < top {
                vec![[a, near], [far, b]]
            } else {
                vec![[a, b]]
            };
            for [a, b] in pieces.into_iter().filter(|[a, b]| b - a > 0.05) {
                slab(
                    s,
                    LINE,
                    f,
                    [(a * way).min(b * way), (a * way).max(b * way)],
                    [y - 0.012, y],
                    [0.0, 0.012],
                );
            }
        }
        for (a, b) in [
            (FRONT[0], FRONT[1]),
            (FRONT[1], RIDGE),
            (RIDGE, REAR[0]),
            (REAR[0], REAR[1]),
        ] {
            bar(
                s,
                WHITE,
                f,
                [a[0] * way, a[1] - 0.05],
                [b[0] * way, b[1] - 0.05],
                0.14,
                [0.02, 0.1],
            );
        }
        ring(s, WHITE, f, [6.5 * way, 16.6], 0.2, 0.28, [0.0, 0.04]);
        disc(s, C(0x2a2e30), f, [6.5 * way, 16.6], 0.2, 0.02);
    }
}

#[derive(Clone, Copy)]
enum Cap {
    Round,
    Point,
    Flat,
}

/// A dormer that stands on the cornice, with a window of nine panes over nine in its front.
fn dormer(s: &mut Scene, f: Face, u: f32, cap: Cap) {
    let (foot, head, deep) = (if matches!(cap, Cap::Flat) { 13.46 } else { 12.96 }, 15.55, -1.1);
    slab(s, SLATE, f, [u - HALF, u + HALF], [foot, head], [deep, -0.02]);
    slab(
        s,
        WHITE,
        f,
        [u - HALF - 0.02, u + HALF + 0.02],
        [foot, head],
        [-0.02, 0.05],
    );
    window(
        s,
        &PAINT,
        f.moved(0.0, 0.0, 0.05),
        [u, 0.42],
        [foot + 0.3, 15.35],
        Sash {
            panes: [3, 2],
            shutters: false,
            cornice: false,
        },
    );
    let over = [u - HALF - 0.2, u + HALF + 0.2];
    slab(s, WHITE, f, over, [head, head + 0.14], [deep, 0.24]);
    let top = head + 0.14;
    let shape: Vec<[f32; 2]> = match cap {
        Cap::Flat => vec![
            [over[0], top],
            [over[1], top],
            [over[1] - 0.1, top + 0.1],
            [over[0] + 0.1, top + 0.1],
        ],
        Cap::Point => vec![
            [over[0], top],
            [over[1], top],
            [over[1], top + 0.1],
            [u, top + 0.42],
            [over[0], top + 0.1],
        ],
        Cap::Round => arch(u, HALF + 0.2, top + 0.06, 0.32, 10)
            .into_iter()
            .chain([[over[1], top], [over[0], top]])
            .collect(),
    };
    prism(s, WHITE, f, &shape, [deep, 0.3]);
}
