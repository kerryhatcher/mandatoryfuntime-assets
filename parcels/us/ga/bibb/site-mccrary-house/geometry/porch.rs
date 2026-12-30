//! The porch: turned posts on square feet, arched boards with sawn brackets, turned rails, a row of dentils under the
//! eaves, and lattice under the floor where the ground falls away.

use super::*;

const BEAM: f32 = 6.98;
/// The edge of the porch roof.
const EDGE: f32 = 7.3;
/// The foot, the rise and the top of the arched boards.
const ARCH: [f32; 3] = [6.35, 0.45, BEAM];

/// The line of the posts, from the right end round the front, the left and the back.
const ROUND: [[f32; 2]; 6] = [
    [9.05, 9.6],
    [9.05, 1.05],
    [-8.15, 1.05],
    [-8.15, 16.15],
    [1.65, 16.15],
    [1.65, 14.3],
];
/// How many spans each part of the line has. The last is short, and has no arch.
const SPANS: [usize; 4] = [4, 8, 7, 4];

fn spans() -> impl Iterator<Item = [[f32; 2]; 2]> {
    SPANS.into_iter().enumerate().flat_map(|(k, count)| {
        let (a, b) = (Vec2::from(ROUND[k]), Vec2::from(ROUND[k + 1]));
        (0..count).map(move |i| {
            [
                a.lerp(b, i as f32 / count as f32).into(),
                a.lerp(b, (i + 1) as f32 / count as f32).into(),
            ]
        })
    })
}

fn posts() -> impl Iterator<Item = [f32; 2]> {
    spans().map(|[a, _]| a).chain([ROUND[4]])
}

/// The rails. The one at the head of the steps is in two short parts.
fn rails() -> Vec<[[f32; 2]; 2]> {
    let mut all = Vec::new();
    for [a, b] in spans() {
        let (l, r) = (a[0].min(b[0]), a[0].max(b[0]));
        if a[1] == b[1] && a[1] < 2.0 && r > MIDDLE - 0.95 && l < MIDDLE + 0.95 {
            all.extend(
                [[r, MIDDLE + 0.95], [MIDDLE - 0.95, l]]
                    .into_iter()
                    .filter(|w| w[0] - w[1] > 0.2)
                    .map(|w| w.map(|u| [u, a[1]])),
            );
        } else {
            all.push([a, b]);
        }
    }
    all.extend([[ROUND[4], ROUND[5]], [[HOUSE[2], 9.6], ROUND[0]]]);
    all
}

const CHEEKS: [f32; 2] = [MIDDLE - 0.98, MIDDLE + 0.98];

pub fn draw(s: &mut Scene) {
    for p in posts() {
        post(s, p);
    }
    for [a, b] in rails() {
        balusters(s, WHITE, &SITE, &[a, b], FLOOR);
    }
    for [a, b] in spans() {
        // `between` looks to the left of the way from `a` to `b`, which here is into the house.
        let (f, half) = SITE.between(b, a);
        arch_board(s, [WHITE, SHADE], f, [-half, half], ARCH);
        let count = (half * 2.0 / 0.2) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            slab(
                s,
                WHITE,
                f,
                [u - 0.045, u + 0.045],
                [BEAM - 0.13, BEAM - 0.02],
                [0.05, 0.1],
            );
        }
    }
    for u in CHEEKS {
        let f = SITE.right(u);
        let shape = [
            [-1.25, FOOT],
            [0.88, FOOT],
            [0.88, FLOOR - 0.02],
            [0.6, FLOOR - 0.02],
            [-0.9, 3.3],
            [-1.25, 3.3],
        ];
        prism(s, M(Mat::Concrete), f, &shape, [-0.13, 0.13]);
        poly(
            s,
            M(Mat::Concrete),
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            },
            &shape.map(|[u, v]| [-u, v]),
            0.13,
        );
    }
    roof(s);
    lattice(s, SITE.left(DECKS[1][0]), [-16.3, -6.5], 0.9);
    lattice(s, SITE.behind(DECKS[2][3]), [-1.8, 8.3], 0.0);
}

fn post(s: &mut Scene, [u, v]: [f32; 2]) {
    SITE.cuboid(
        s,
        WHITE,
        [u - 0.09, u + 0.09],
        [FLOOR, FLOOR + 0.92],
        [v - 0.09, v + 0.09],
    );
    let at = SITE.at(u, v);
    let turned = [
        (0.92, 0.085),
        (0.96, 0.095),
        (1.0, 0.06),
        (1.06, 0.09),
        (1.12, 0.06),
        (1.2, 0.085),
        (1.35, 0.09),
        (1.5, 0.062),
        (1.9, 0.056),
        (1.94, 0.08),
        (1.98, 0.058),
        (2.08, 0.062),
    ];
    lathe(s, WHITE, [at.x, at.y], &turned.map(|(y, r)| (FLOOR + y, r)), 10, 0.0);
    for (half, y) in [(0.1, [2.08, 2.12]), (0.13, [2.12, 2.18])] {
        SITE.cuboid(
            s,
            WHITE,
            [u - half, u + half],
            y.map(|y| FLOOR + y),
            [v - half, v + half],
        );
    }
    SITE.cuboid(
        s,
        WHITE,
        [u - 0.075, u + 0.075],
        [FLOOR + 2.18, BEAM],
        [v - 0.075, v + 0.075],
    );
}

/// The lean-to roof on all four sides, with its ceiling and the board along its edge.
fn roof(s: &mut Scene) {
    let paint = [ROOF, WHITE];
    let ([l, near, r, _], back) = (
        [DECKS[0][0] - 0.3, DECKS[0][1] - 0.3, DECKS[0][2] + 0.3, 0.0],
        DECKS[2][3] + 0.3,
    );
    let [u0, v0, u1, v1] = HOUSE;
    let (top, end) = (LEAN, STRIP[1]);
    SITE.slope(
        s,
        paint,
        &[[l, EDGE, near], [r, EDGE, near], [u1, top, v0], [u0, top, v0]],
    );
    SITE.slope(
        s,
        paint,
        &[[l, EDGE, near], [u0, top, v0], [u0, top, v1], [l, EDGE, back]],
    );
    SITE.slope(
        s,
        paint,
        &[
            [l, EDGE, back],
            [u0, top, v1],
            [WING[0], top, v1],
            [WING[0], EDGE, back],
        ],
    );
    SITE.slope(
        s,
        paint,
        &[
            [r, EDGE, near],
            [r, EDGE, end + 0.2],
            [u1, top, end + 0.2],
            [u1, top, v0],
        ],
    );
    let (low, high) = (EDGE - 0.17, EDGE - 0.012);
    SITE.cuboid(s, WHITE, [l, r], [low, high], [near, near + 0.1]);
    SITE.cuboid(s, WHITE, [l, l + 0.1], [low, high], [near + 0.1, back - 0.1]);
    SITE.cuboid(s, WHITE, [l, WING[0]], [low, high], [back - 0.1, back]);
    SITE.cuboid(s, WHITE, [r - 0.1, r], [low, high], [near + 0.1, end + 0.2]);
    let ceiling = C(0xbfcfcb);
    for [a, b, c, d] in DECKS {
        SITE.level(s, ceiling, &[[a, b], [c, b], [c, d], [a, d]], BEAM + 0.04, false);
    }
    // Soffits from the arched boards out to the edge.
    for [a, b, c, d] in [
        [l, near, r, DECKS[0][1]],
        [l, DECKS[0][1], DECKS[0][0], back],
        [DECKS[0][0], DECKS[2][3], WING[0], back],
        [DECKS[0][2], DECKS[0][1], r, end + 0.2],
    ] {
        SITE.level(s, WHITE, &[[a, b], [c, b], [c, d], [a, d]], low - 0.01, false);
    }
    poly(
        s,
        WHITE,
        SITE.behind(end + 0.12),
        &[
            [-r + 0.1, BEAM + 0.05],
            [-u1, BEAM + 0.05],
            [-u1, top - 0.05],
            [-r + 0.1, EDGE - 0.05],
        ],
        0.0,
    );
    poly(
        s,
        WHITE,
        SITE.right(WING[0] - 0.01),
        &[
            [v1, BEAM + 0.05],
            [back - 0.1, BEAM + 0.05],
            [back - 0.1, EDGE - 0.03],
            [v1, top - 0.05],
        ],
        0.0,
    );
}

/// Crossed laths over the dark under the floor.
fn lattice(s: &mut Scene, f: Face, [a, b]: [f32; 2], foot: f32) {
    let top = FLOOR - 0.2;
    panel(s, DARK, f, [a, b], [foot, top], 0.01);
    let (rise, every) = (top - foot, 0.32);
    let count = ((b - a) / every) as i32;
    for i in -((rise / every) as i32)..count {
        let from = a + i as f32 * every;
        for (way, d) in [(1.0, [0.012, 0.022]), (-1.0, [0.022, 0.03])] {
            // Each lath is cut off at the ends of the panel.
            let (t0, t1) = ((a - from).max(0.0), (b - from).min(rise));
            if t1 - t0 > 0.1 {
                let (p, q) = ([from + t0, foot + t0], [from + t1, foot + t1]);
                let turn = |[u, y]: [f32; 2]| if way > 0.0 { [u, y] } else { [a + b - u, y] };
                bar(s, WHITE, f, turn(p), turn(q), 0.05, d);
            }
        }
    }
    slab(s, WHITE, f, [a, b], [top - 0.02, FLOOR - 0.01], [0.0, 0.05]);
    for u in [a, b - 0.12] {
        slab(s, WHITE, f, [u, u + 0.12], [foot, top - 0.02], [0.0, 0.045]);
    }
}
