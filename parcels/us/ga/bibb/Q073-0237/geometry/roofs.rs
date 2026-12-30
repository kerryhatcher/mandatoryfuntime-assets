//! The roofs: a hip with a flat top, the bay's own, gables at the sides, two wings behind with a level strip between them,
//! the low wing, dormers and chimneys.

use super::*;
use crate::city::world::house;

const FLAT: [f32; 4] = [-4.0, 4.9, 1.9, 10.5];
const PEAK: f32 = 41.7;
const PAINTS: [Ink; 3] = [ROOF, WHITE, WHITE];

pub fn draw(s: &mut Scene) {
    let (l, r) = (HOUSE[0] - 0.45, HOUSE[2] + 0.45);
    SITE.hip(s, ROOF, [l, 0.95, r, 14.0], FLAT, [EAVES, PEAK]);
    SITE.level(s, C(0xd9d8d2), &corners(FLAT), PEAK + 0.02, true);
    cresting(s);
    // Boards under the edges.
    for [u0, v0, u1, v1] in [
        [BAY[4][0] + 0.4, 0.95, r, 1.07],
        [r - 0.12, 1.07, r, REAR[3] + 0.35],
        [l, 1.6, l + 0.12, 20.7],
        [l + 0.12, 20.58, HIP[2] + 0.4, 20.7],
    ] {
        SITE.cuboid(s, WHITE, [u0, u1], [EAVES - 0.14, EAVES - 0.01], [v0, v1]);
    }
    bay(s);
    wings(s);
    SITE.gable(s, PAINTS, [-1.0, 6.7, r + 0.15, 10.5], false, [EAVES + 0.05, 40.7], 0.4);
    SITE.gable(s, PAINTS, [l - 0.15, 6.3, -2.0, 10.3], false, [EAVES + 0.05, 40.8], 0.4);
    dormer(s, SITE.facing(2.1), 1.35, 39.1, true);
    dormer(s, SITE.right(3.4), 4.2, 39.1, false);
    dormer(s, SITE.left(-6.9), -3.9, 39.1, false);
    for (at, top) in [([-4.7, 5.8], 43.7), ([-4.2, 16.1], 43.2), ([1.5, 8.3], 43.2)] {
        SITE.chimney(s, WHITE, at, [0.42, 0.3], [39.0, top]);
    }
}

fn corners([u0, v0, u1, v1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

/// The iron spikes round the flat top.
fn cresting(s: &mut Scene) {
    let ring = corners(FLAT);
    for i in 0..4 {
        let (f, half) = SITE.between(ring[i], ring[(i + 1) % 4]);
        for y in [0.06, 0.2] {
            slab(s, IRON, f, [-half, half], [PEAK + y, PEAK + y + 0.03], [-0.015, 0.015]);
        }
        let count = (half * 2.0 / 0.3).round() as usize;
        for k in 0..count {
            let u = -half + (k as f32 + 0.5) * half * 2.0 / count as f32;
            slab(
                s,
                IRON,
                f,
                [u - 0.012, u + 0.012],
                [PEAK + 0.02, PEAK + 0.42],
                [-0.012, 0.012],
            );
            for (out, d) in [
                (f, 0.014),
                (
                    Face {
                        right: -f.right,
                        out: -f.out,
                        ..f
                    },
                    0.014,
                ),
            ] {
                let u = if out.right == f.right { u } else { -u };
                poly(
                    s,
                    IRON,
                    out,
                    &[
                        [u - 0.07, PEAK + 0.3],
                        [u, PEAK + 0.24],
                        [u + 0.07, PEAK + 0.3],
                        [u, PEAK + 0.46],
                    ],
                    d,
                );
            }
        }
    }
}

/// Five slopes that rise from the sides of the bay to a ridge.
fn bay(s: &mut Scene) {
    let edge = house::offset(&BAY, 0.42);
    let (tip, end) = ([-4.85, 41.25, 1.95], [-4.85, 41.25, 5.2]);
    let e = |i: usize| [edge[i][0], EAVES + 0.01, edge[i][1]];
    for i in 1..4 {
        SITE.slope(s, [ROOF, WHITE], &[e(i), e(i + 1), tip]);
    }
    for (i, u) in [(1, edge[1][0]), (4, edge[4][0])] {
        SITE.slope(s, [ROOF, WHITE], &[e(i), tip, end, [u, EAVES + 0.01, 5.2]]);
    }
    SITE.run(s, WHITE, &BAY[1..5], [0.3, 0.41], [EAVES - 0.14, EAVES - 0.01]);
    SITE.level(s, WHITE, &edge[1..5], EAVES - 0.02, false);
}

fn wings(s: &mut Scene) {
    let (l, r, valley) = (HOUSE[0] - 0.45, HOUSE[2] + 0.45, -1.85);
    let (left, right) = ([-5.0, 41.2], [1.3, 40.95]);
    let (end, tip, hip) = (REAR[3] + 0.35, 18.8, 20.7);
    let under = [ROOF, WHITE];
    SITE.slope(
        s,
        under,
        &[
            [l, EAVES, 12.0],
            [l, EAVES, hip],
            [left[0], left[1], tip],
            [left[0], left[1], 9.0],
        ],
    );
    SITE.slope(
        s,
        under,
        &[
            [left[0], left[1], 9.0],
            [left[0], left[1], tip],
            [valley, EAVES, hip],
            [valley, EAVES, 9.0],
        ],
    );
    SITE.slope(
        s,
        under,
        &[[l, EAVES, hip], [valley, EAVES, hip], [left[0], left[1], tip]],
    );
    SITE.slope(
        s,
        under,
        &[
            [right[0], right[1], 9.0],
            [right[0], right[1], end],
            [r, EAVES, end],
            [r, EAVES, 12.0],
        ],
    );
    SITE.slope(
        s,
        under,
        &[
            [right[0], right[1], 9.0],
            [right[0], right[1], end],
            [valley, EAVES, end],
            [valley, EAVES, 9.0],
        ],
    );
    // The level strip that sheds the water between the wings.
    let strip = 39.4;
    SITE.level(
        s,
        C(0xd9d8d2),
        &[[-3.2, 10.3], [0.05, 10.3], [-0.2, end - 0.1], [-3.2, end - 0.1]],
        strip,
        true,
    );
    let f = SITE.behind(end - 0.1);
    poly(s, WHITE, f, &[[0.2, strip], [-valley, EAVES + 0.05], [3.2, strip]], 0.0);
    // The gable, with a round vent and short returns of the eaves.
    let f = SITE.behind(REAR[3]);
    poly(
        s,
        WHITE,
        f,
        &[
            [-HOUSE[2], EAVES - 0.05],
            [-HOUSE[2], 38.45],
            [-right[0], right[1] - 0.07],
            [-valley, EAVES - 0.05],
        ],
        0.0,
    );
    for (a, b) in [
        ([-r, EAVES], [-right[0], right[1]]),
        ([-right[0], right[1]], [-valley, EAVES]),
    ] {
        bar(s, WHITE, f, [a[0], a[1] - 0.13], [b[0], b[1] - 0.13], 0.2, [0.27, 0.34]);
    }
    for u in [-r, -valley - 1.0] {
        slab(s, WHITE, f, [u, u + 0.95], [EAVES - 0.14, EAVES], [0.0, 0.33]);
    }
    ring(s, WHITE, f, [-right[0], 39.7], 0.24, 0.33, [0.0, 0.04]);
    disc(s, C(0x1b1e20), f, [-right[0], 39.7], 0.24, 0.015);
    low_wing(s);
}

fn low_wing(s: &mut Scene) {
    let (ridge, near, end) = ([-5.0, 39.35], 19.2, BACK[3] + 0.35);
    let (l, r) = ([BACK[0] - 0.4, 37.15], [BACK[2] + 0.4, 37.5]);
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [l[0], l[1], 20.4],
            [l[0], l[1], end],
            [ridge[0], ridge[1], end],
            [ridge[0], ridge[1], near],
        ],
    );
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [ridge[0], ridge[1], near],
            [ridge[0], ridge[1], end],
            [r[0], r[1], end],
            [r[0], r[1], 20.4],
        ],
    );
    let f = SITE.behind(BACK[3]);
    poly(
        s,
        WHITE,
        f,
        &[
            [-BACK[2], 37.1],
            [-BACK[2], 37.7],
            [-ridge[0], ridge[1] - 0.07],
            [-BACK[0], 37.35],
            [-BACK[0], 37.1],
        ],
        0.0,
    );
    for (a, b) in [
        ([-r[0], r[1]], [-ridge[0], ridge[1]]),
        ([-ridge[0], ridge[1]], [-l[0], l[1]]),
    ] {
        bar(
            s,
            WHITE,
            f,
            [a[0], a[1] - 0.12],
            [b[0], b[1] - 0.12],
            0.17,
            [0.27, 0.34],
        );
    }
    let [_, v0, u1, v1] = GLAZED;
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [-2.75, 37.72, v0 - 0.1],
            [u1 + 0.35, 37.18, v0 - 0.1],
            [u1 + 0.35, 37.18, v1 + 0.3],
            [-2.75, 37.72, v1 + 0.3],
        ],
    );
    let f = SITE.behind(v1);
    poly(
        s,
        WHITE,
        f,
        &[[-u1, 37.05], [-u1, 37.23], [-GLAZED[0], 37.68], [-GLAZED[0], 37.05]],
        0.0,
    );
}

/// A small gabled dormer with a louvred opening, which is arched or comes to a point. `f` is its front.
fn dormer(s: &mut Scene, f: Face, u: f32, foot: f32, arched: bool) {
    let (half, wall, peak, deep) = (0.5, foot + 1.05, foot + 1.65, -2.1);
    slab(s, WHITE, f, [u - half, u + half], [foot - 0.6, wall], [deep, 0.0]);
    poly(
        s,
        WHITE,
        f,
        &[[u - half, wall], [u + half, wall], [u, peak - 0.12]],
        0.0,
    );
    for way in [-1.0, 1.0] {
        let low = u + way * (half + 0.22);
        let y = wall - 0.2;
        let slope = [
            f.p(low, y, 0.22),
            f.p(u, peak, 0.22),
            f.p(u, peak, deep),
            f.p(low, y, deep),
        ];
        let above = slope[0].lerp(slope[2], 0.5) + Vec3::Y * 9.0;
        sheet3(s, ROOF, &slope, above);
        sheet3(s, WHITE, &slope.map(|p| p - Vec3::Y * 0.03), above - Vec3::Y * 18.0);
        bar(s, WHITE, f, [low, y - 0.09], [u, peak - 0.09], 0.14, [0.14, 0.21]);
    }
    let (w, spring) = (0.27, foot + 0.7);
    let head = if arched {
        arch(u, w, spring, w, 10)
    } else {
        vec![[u - w, spring], [u, spring + 0.32], [u + w, spring]]
    };
    let shape: Vec<_> = head
        .into_iter()
        .chain([[u + w, foot + 0.08], [u - w, foot + 0.08]])
        .collect();
    poly(s, C(0x33413a), f, &shape, 0.012);
    for i in 0..7 {
        let y = foot + 0.14 + i as f32 * 0.085;
        slab(
            s,
            C(0x4c5a52),
            f,
            [u - w + 0.02, u + w - 0.02],
            [y, y + 0.03],
            [0.012, 0.03],
        );
    }
}
