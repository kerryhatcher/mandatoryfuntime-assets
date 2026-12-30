//! The porch: square posts with brackets, scalloped arches between them, and rails with rows of cut lozenges.

use super::*;

/// The line of the posts of the stoop, and of the porch at both its sides.
const NEAR: f32 = STOOP[1] + 0.15;
const LINE_V: f32 = PORCH[1] + 0.15;
/// The posts from left to right: those of the stoop are the four in the middle.
const STOOP_POSTS: [f32; 4] = [-2.25, MIDDLE - 0.85, MIDDLE + 0.85, 2.55];
const LEFT_POSTS: [f32; 3] = [-6.55, -4.45, -2.35];
const RIGHT_POSTS: [f32; 3] = [2.65, 4.7, 6.75];

/// Each span between two posts, and whether a rail closes it.
fn spans() -> Vec<([[f32; 2]; 2], bool)> {
    let row = |posts: &[f32], v: f32| posts.windows(2).map(|w| [[w[0], v], [w[1], v]]).collect::<Vec<_>>();
    let mut all: Vec<_> = row(&STOOP_POSTS, NEAR)
        .into_iter()
        .enumerate()
        .map(|(i, span)| (span, i != 1))
        .collect();
    all.extend(
        row(&LEFT_POSTS, LINE_V)
            .into_iter()
            .chain(row(&RIGHT_POSTS, LINE_V))
            .map(|span| (span, true)),
    );
    all.push(([[LEFT_POSTS[0], HOUSE[1]], [LEFT_POSTS[0], LINE_V]], true));
    all.push(([[RIGHT_POSTS[2], LINE_V], [RIGHT_POSTS[2], HOUSE[1]]], true));
    all.push(([[STOOP_POSTS[0], LINE_V], [STOOP_POSTS[0], NEAR]], true));
    all.push(([[STOOP_POSTS[3], NEAR], [STOOP_POSTS[3], LINE_V]], true));
    all
}

fn posts() -> impl Iterator<Item = [f32; 2]> {
    let side = [
        LEFT_POSTS[0],
        LEFT_POSTS[1],
        LEFT_POSTS[2] - 0.12,
        RIGHT_POSTS[0] + 0.12,
        RIGHT_POSTS[1],
        RIGHT_POSTS[2],
    ];
    STOOP_POSTS
        .into_iter()
        .map(|u| [u, NEAR])
        .chain(side.into_iter().map(|u| [u, LINE_V]))
}

const CHEEKS: [f32; 2] = [MIDDLE - 0.86, MIDDLE + 0.86];

pub fn draw(s: &mut Scene) {
    for [u, v] in posts() {
        pillar(s, &PAINT, &SITE, [u, v], [FLOOR + 0.82, BEAM - 0.42], 0.075);
        SITE.cuboid(s, WHITE, [u - 0.1, u + 0.1], [FLOOR, FLOOR + 0.82], [v - 0.1, v + 0.1]);
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.075, u + 0.075],
            [BEAM - 0.42, BEAM],
            [v - 0.075, v + 0.075],
        );
        // A curved bracket stands out under the eaves.
        let side = SITE.right(u);
        let out = v - 0.075;
        let shape = [
            [out, BEAM - 0.4],
            [out - 0.05, BEAM - 0.36],
            [out - 0.07, BEAM - 0.1],
            [out - 0.16, BEAM + 0.08],
            [out - 0.3, BEAM + 0.18],
            [out - 0.32, BEAM + 0.42],
            [out, BEAM + 0.42],
        ];
        prism(s, SHADE, side, &shape, [-0.045, 0.045]);
        prism(
            s,
            SHADE,
            Face {
                right: -side.right,
                out: -side.out,
                ..side
            },
            &shape.map(|[u, v]| [-u, v]),
            [-0.045, 0.045],
        );
    }
    for ([a, b], closed) in spans() {
        let (f, half) = SITE.between(a, b);
        arch_board(s, f, half);
        slab(s, WHITE, f, [-half, half], [BEAM, EAVES - 0.12], [-0.07, 0.07]);
        slab(s, SHADE, f, [-half, half], [BEAM + 0.3, BEAM + 0.35], [0.07, 0.1]);
        if closed {
            rail(s, f, half);
        }
    }
    roofs(s);
    for u in CHEEKS {
        let f = SITE.right(u);
        let shape = [
            [-3.35, FOOT],
            [STOOP[1] - 0.01, FOOT],
            [STOOP[1] - 0.01, FLOOR - 0.02],
            [-3.35, 29.75],
        ];
        prism(s, M(Mat::RedBrick), f, &shape, [-0.1, 0.1]);
        poly(
            s,
            M(Mat::RedBrick),
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            },
            &shape.map(|[u, v]| [-u, v]),
            0.1,
        );
    }
    for way in [-1.0, 1.0] {
        let lamp = SITE.p3(MIDDLE + way * 1.05, 32.62, HOUSE[1] - 0.16);
        lantern(s, lamp, 33.08);
    }
}

/// A board between two posts, cut along its lower edge into an arch of small scallops.
fn arch_board(s: &mut Scene, f: Face, half: f32) {
    let (w, rise) = (half - 0.08, 0.36);
    if w < 0.3 {
        return;
    }
    const PARTS: usize = 32;
    let edge = |i: usize| {
        let t = i as f32 / PARTS as f32 * 2.0 - 1.0;
        let arch = rise * (1.0 - t.powi(4)).max(0.0).sqrt();
        let cut = 0.035 * (i as f32 / PARTS as f32 * 8.0 * std::f32::consts::PI).sin().abs();
        [t * w, BEAM - 0.42 + (arch - cut).max(0.0)]
    };
    for i in 0..PARTS {
        let ([u0, y0], [u1, y1]) = (edge(i), edge(i + 1));
        for (f, way) in [
            (f, 1.0),
            (
                Face {
                    right: -f.right,
                    out: -f.out,
                    ..f
                },
                -1.0,
            ),
        ] {
            quad(
                s,
                WHITE,
                [
                    f.p(way * u0, y0, 0.03),
                    f.p(way * u1, y1, 0.03),
                    f.p(way * u1, BEAM, 0.03),
                    f.p(way * u0, BEAM, 0.03),
                ],
                f.out,
            );
        }
        let slope = f.right * (y1 - y0) - Vec3::Y * (u1 - u0);
        quad(
            s,
            SHADE,
            [
                f.p(u0, y0, -0.03),
                f.p(u1, y1, -0.03),
                f.p(u1, y1, 0.03),
                f.p(u0, y0, 0.03),
            ],
            slope.normalize(),
        );
    }
}

/// A board with two rows of lozenges cut through it, between rails.
fn rail(s: &mut Scene, f: Face, half: f32) {
    let w = half - 0.1;
    if w < 0.1 {
        return;
    }
    slab(s, WHITE, f, [-w, w], [FLOOR + 0.1, FLOOR + 0.17], [-0.045, 0.045]);
    slab(s, WHITE, f, [-w, w], [FLOOR + 0.7, FLOOR + 0.78], [-0.06, 0.06]);
    slab(s, WHITE, f, [-w, w], [FLOOR + 0.17, FLOOR + 0.7], [-0.012, 0.012]);
    let count = ((w * 2.0 / 0.15).round() as usize).max(1);
    let every = w * 2.0 / count as f32;
    for (f, i) in [
        f,
        Face {
            right: -f.right,
            out: -f.out,
            ..f
        },
    ]
    .into_iter()
    .flat_map(|f| (0..count).map(move |i| (f, i)))
    {
        let u = -w + (i as f32 + 0.5) * every;
        for (at, tall) in [(FLOOR + 0.32, 0.1), (FLOOR + 0.55, 0.1)] {
            poly(
                s,
                C(0x5d625f),
                f,
                &[[u, at - tall], [u + 0.045, at], [u, at + tall], [u - 0.045, at]],
                0.016,
            );
        }
    }
}

/// The low roof at both sides, and the gable over the stoop with a round vent.
fn roofs(s: &mut Scene) {
    let edge = PORCH[1] - 0.45;
    let (near, wall) = ([-2.62, 2.92], 1.5);
    for u in [[HOUSE[0] - 0.4, near[0]], [near[1], HOUSE[2] + 0.4]] {
        SITE.slope(
            s,
            [ROOF, WHITE],
            &[
                [u[0], EAVES, edge],
                [u[1], EAVES, edge],
                [u[1], outside::BREAK, wall],
                [u[0], outside::BREAK, wall],
            ],
        );
        SITE.cuboid(s, WHITE, u, [EAVES - 0.14, EAVES - 0.02], [edge, edge + 0.12]);
    }
    let (peak, low, front) = (36.15, 34.0, STOOP[1] - 0.35);
    for u in near {
        SITE.slope(
            s,
            [ROOF, WHITE],
            &[
                [u, low, front],
                [MIDDLE, peak, front],
                [MIDDLE, peak, 4.9],
                [u, low, 1.4],
            ],
        );
    }
    let f = SITE.facing(STOOP[1] + 0.05);
    poly(
        s,
        WHITE,
        f,
        &[
            [near[0] + 0.3, low - 0.05],
            [near[1] - 0.3, low - 0.05],
            [MIDDLE, peak - 0.2],
        ],
        0.0,
    );
    for i in 1..10 {
        let y = low + i as f32 * 0.17;
        let half = (peak - 0.2 - y) / (peak - 0.15 - low) * 2.4;
        slab(s, LINE, f, [MIDDLE - half, MIDDLE + half], [y - 0.012, y], [0.0, 0.012]);
    }
    for u in near {
        bar(s, WHITE, f, [u, low - 0.09], [MIDDLE, peak - 0.09], 0.17, [0.02, 0.4]);
    }
    slab(
        s,
        WHITE,
        f,
        [near[0], near[1]],
        [EAVES - 0.14, low - 0.04],
        [-0.05, 0.4],
    );
    ring(s, WHITE, f, [MIDDLE, 34.95], 0.17, 0.25, [0.0, 0.05]);
    disc(s, C(0x4a4f50), f, [MIDDLE, 34.95], 0.17, 0.02);
    for i in -2..=2 {
        let y = 34.95 + i as f32 * 0.06;
        let half = (0.17f32.powi(2) - (y - 34.95).powi(2)).sqrt() - 0.01;
        slab(
            s,
            SHADE,
            f,
            [MIDDLE - half, MIDDLE + half],
            [y - 0.012, y + 0.012],
            [0.02, 0.035],
        );
    }
    let ceiling = C(0xbfcfcb);
    SITE.level(
        s,
        ceiling,
        &[
            [PORCH[0], PORCH[1]],
            [PORCH[2], PORCH[1]],
            [PORCH[2], HOUSE[1]],
            [PORCH[0], HOUSE[1]],
        ],
        BEAM + 0.2,
        false,
    );
    SITE.level(
        s,
        ceiling,
        &[
            [STOOP[0], STOOP[1] + 0.1],
            [STOOP[2], STOOP[1] + 0.1],
            [STOOP[2], STOOP[3]],
            [STOOP[0], STOOP[3]],
        ],
        BEAM + 0.2,
        false,
    );
}
