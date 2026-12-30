//! The roofs with their dormers, the chimneys, the vents in the gables, and the ceilings. Places are `[u, v]`.

use super::super::joseph_league_house::{Cover, shingles};
use super::*;
use plan::{DORMER, KNEE};

/// A slope: its eave from one end to the other, and its ridge in the same order, as `[u, y, v]`.
type Slope = [[f32; 3]; 4];

/// The ridge of the wing is over the middle of the hall. Each half of its roof is that of the other seen in a mirror.
const MIDDLE: f32 = 8.0;
const PEAK: f32 = 63.0;

fn slopes() -> Vec<(Slope, [bool; 2])> {
    let front = |v: f32| {
        [
            [0.35, 61.35, v],
            [14.65, 61.35, v],
            [14.65, 63.1, 5.45],
            [0.35, 63.1, 5.45],
        ]
    };
    let mut all = vec![(front(2.2), [true; 2]), (front(8.7), [true; 2])];
    let [d0, d1] = DORMER;
    let up = |[a, b]: [[f32; 2]; 2], [v0, v1]: [f32; 2]| {
        [[a[0], a[1], v0], [a[0], a[1], v1], [b[0], b[1], v1], [b[0], b[1], v0]]
    };
    let (eave, sill, brow, top) = ([1.5, 58.1], [3.0, 59.23], [4.95, 60.7], [5.81, 61.35]);
    let half: Vec<(Slope, [bool; 2])> = vec![
        (up([eave, top], [8.38, d0]), [false; 2]),
        (up([eave, top], [d1, 17.25]), [false, true]),
        (up([eave, sill], [d0, d1]), [false; 2]),
        (up([brow, top], [d0, d1]), [false; 2]),
        // Above the eaves of the high part it runs on over that, up to its ridge.
        (
            [
                [5.81, 61.35, 8.6],
                [5.81, 61.35, 17.25],
                [MIDDLE, PEAK, 17.25],
                [MIDDLE, PEAK, 5.6],
            ],
            [false, true],
        ),
        // The dormer.
        (
            [
                [2.75, 60.72, 11.35],
                [4.97, 60.72, 11.35],
                [6.0, 61.5, 12.45],
                [2.75, 61.5, 12.45],
            ],
            [true, false],
        ),
        (
            [
                [2.75, 60.72, 13.55],
                [4.97, 60.72, 13.55],
                [6.0, 61.5, 12.45],
                [2.75, 61.5, 12.45],
            ],
            [true, false],
        ),
    ];
    for (slope, ends) in half {
        all.push((slope, ends));
        all.push((slope.map(|[u, y, v]| [2.0 * MIDDLE - u, y, v]), ends));
    }
    // The small gable behind.
    for u in [2.55, 5.95] {
        all.push((
            [
                [u, 58.45, 16.92],
                [u, 58.45, 21.75],
                [4.25, 59.85, 21.75],
                [4.25, 59.85, 16.92],
            ],
            [false, true],
        ));
    }
    // The building behind the house.
    for u in [16.65, 24.15] {
        all.push((
            [
                [u, 58.4, 20.1],
                [u, 58.4, 29.7],
                [20.4, 60.05, 29.7],
                [20.4, 60.05, 20.1],
            ],
            [true; 2],
        ));
    }
    all
}

/// The porch's roof of metal, with a hip at each end.
const PORCH_ROOF: [Slope; 3] = [
    [
        [0.35, 57.98, -1.35],
        [14.65, 57.98, -1.35],
        [13.4, 58.9, 2.58],
        [1.6, 58.9, 2.58],
    ],
    [
        [0.35, 57.98, 2.58],
        [0.35, 57.98, -1.35],
        [1.59, 58.9, 2.57],
        [1.6, 58.9, 2.58],
    ],
    [
        [14.65, 57.98, -1.35],
        [14.65, 57.98, 2.58],
        [13.4, 58.9, 2.58],
        [13.41, 58.9, 2.57],
    ],
];

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([0.7, 2.6, 14.3, 8.3]), 62.6),
        (area([3.5, 8.3, 12.5, 16.9]), 61.5),
        (area([1.9, 8.3, 14.1, 16.9]), 59.0),
        (area([0.55, -1.15, 14.45, 2.6]), 58.5),
        (area([5.6, 16.9, 14.3, 21.4]), 57.75),
        (area([2.9, 16.9, 5.6, 21.4]), 59.4),
        (area([17.0, 20.4, 23.8, 29.4]), 59.6),
    ]
}

const COVER: Cover = Cover {
    inks: [C(0x54585a), C(0x5c6062), C(0x4d5153), C(0x636769)],
    line: C(0x35383a),
    soffit: C(0xdcdbd2),
    fascia: WHITE,
};

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(2619);
    for (slope, ends) in slopes() {
        shingles(s, slope.map(|[u, y, v]| SITE.p3(u, y, v)), &COVER, ends, &mut dice);
    }
    let ink = C(0x494d4f);
    for (r, y) in [
        ([0.35, 5.35, 14.65, 5.55], 63.1),
        ([7.9, 5.6, 8.1, 17.25], PEAK),
        ([2.75, 12.37, 6.0, 12.53], 61.5),
        ([10.0, 12.37, 13.25, 12.53], 61.5),
        ([4.17, 16.92, 4.33, 21.75], 59.85),
        ([20.3, 20.1, 20.5, 29.7], 60.05),
    ] {
        cube_on(s, ink, r, [y - 0.07, y + 0.025]);
    }
    metal(s);
    // The low roof behind, and the light one that stands on it.
    cube_on(s, WHITE, [5.6, 16.92, 14.5, 21.65], [57.5, 57.72]);
    cube_on(s, C(0x4a4d4f), [5.6, 16.92, 14.45, 21.6], [57.72, 57.76]);
    cube_on(s, WHITE, [6.5, 16.92, 11.0, 18.5], [57.76, 58.4]);
    cube_on(s, C(0x9aa3a6), [6.42, 16.92, 11.08, 18.58], [58.4, 58.46]);
    dormers(s);
    chimneys(s);
    cornices(s);
    ceilings(s);
}

fn metal(s: &mut Scene) {
    let (rust, seam) = (C(0x6e4334), C(0x54332a));
    for (i, slope) in PORCH_ROOF.into_iter().enumerate() {
        let c = slope.map(|[u, y, v]| SITE.p3(u, y, v));
        sheet3(s, rust, &c, c[0] + Vec3::Y * 500.0);
        let below = c.map(|p| p - Vec3::Y * 0.07);
        sheet3(s, COVER.soffit, &below, below[0] - Vec3::Y * 500.0);
        let count = ((c[1] - c[0]).length() / 0.45).round() as usize;
        for k in 1..count {
            let foot = c[0].lerp(c[1], k as f32 / count as f32);
            // A seam goes straight up the slope, and ends at the hip.
            let t = if i == 0 {
                let u = 0.35 + 14.3 * k as f32 / count as f32;
                (((u - 0.35) / 1.25).min((14.65 - u) / 1.25)).min(1.0)
            } else {
                let t = k as f32 / count as f32;
                if i == 1 { 1.0 - t } else { t }
            };
            let rise = if i == 0 {
                SITE.p3(0.0, 0.92, 3.93) - SITE.p3(0.0, 0.0, 0.0)
            } else {
                SITE.p3(if i == 1 { 1.25 } else { -1.25 }, 0.92, 0.0) - SITE.p3(0.0, 0.0, 0.0)
            };
            beam(
                s,
                seam,
                foot + Vec3::Y * 0.012,
                foot + rise * t.max(0.03) + Vec3::Y * 0.012,
                [0.025, 0.035],
            );
        }
    }
    for (a, b) in [
        ([0.35, 57.98, -1.35], [1.6, 58.9, 2.58]),
        ([14.65, 57.98, -1.35], [13.4, 58.9, 2.58]),
    ] {
        beam(
            s,
            seam,
            SITE.p3(a[0], a[1] + 0.02, a[2]),
            SITE.p3(b[0], b[1] + 0.02, b[2]),
            [0.06, 0.05],
        );
    }
    for (f, [a, b]) in [
        (SITE.facing(-1.35), [0.35, 14.65]),
        (SITE.left(0.35), [-2.58, 1.35]),
        (SITE.right(14.65), [-1.35, 2.58]),
    ] {
        slab(s, WHITE, f, [a, b], [57.86, 57.99], [-0.05, 0.012]);
    }
}

fn dormers(s: &mut Scene) {
    let [d0, d1] = DORMER;
    for (f, turn) in [(SITE.left(3.05), -1.0f32), (SITE.right(2.0 * MIDDLE - 3.05), 1.0)] {
        poly(
            s,
            SIDING,
            f,
            &[[turn * d0, 60.74], [turn * d1, 60.74], [turn * 12.45, 61.36]],
            0.0,
        );
    }
    for side in [1.0f32, -1.0] {
        let u = |u: f32| if side > 0.0 { u } else { 2.0 * MIDDLE - u };
        let far = SITE.p3(u(4.5), 60.0, -400.0);
        let near = SITE.p3(u(4.5), 60.0, 400.0);
        for (v, way) in [(d0, far), (d1, near)] {
            sheet3(
                s,
                SIDING,
                &[[4.0, 59.85], [4.0, 60.75], [5.1, 60.75]].map(|[a, y]| SITE.p3(u(a), y, v)),
                way,
            );
        }
        for (v, way) in [(d0 + 0.12, near), (d1 - 0.12, far)] {
            sheet3(
                s,
                ATTIC,
                &[[4.0, 59.6], [4.0, 60.51], [5.05, 60.51]].map(|[a, y]| SITE.p3(u(a), y, v)),
                way,
            );
        }
    }
}

const ATTIC: Ink = C(0xd9d3c0);

/// The great chimneys stand outside the ends of the house, and draw in above the lower fireplaces.
fn chimneys(s: &mut Scene) {
    for (wall, out) in [(0.7f32, -1.0f32), (14.3, 1.0)] {
        let r = |deep: f32, half: f32| {
            let far = wall + out * deep;
            [far.min(wall), 5.5 - half, far.max(wall), 5.5 + half]
        };
        cube_on(s, WHITE, r(0.85, 0.98), [FOOT, 57.6]);
        cube_on(s, WHITE, r(0.85, 0.5), [57.6, 64.75]);
        for side in [-1.0f32, 1.0] {
            // The shoulders.
            let f = SITE.right(wall + out * 0.85);
            let (f, turn) = if out > 0.0 {
                (f, 1.0)
            } else {
                (SITE.left(wall - 0.85), -1.0)
            };
            prism(
                s,
                WHITE,
                f,
                &[
                    [turn * (5.5 + side * 0.98), 57.6],
                    [turn * (5.5 + side * 0.48), 57.6],
                    [turn * (5.5 + side * 0.48), 58.75],
                ],
                [-0.85, 0.0],
            );
        }
        cap(s, [r(0.85, 0.5)[0], 5.0, r(0.85, 0.5)[2], 6.0], 64.75);
    }
    for r in [[1.2, 10.5, 1.9, 11.4], [12.85, 10.35, 13.55, 11.25]] {
        let top = if r[0] < 2.0 { 63.9 } else { 62.95 };
        cube_on(s, WHITE, r, [if r[0] < 2.0 { FOOT } else { 58.0 }, top]);
        cap(s, r, top);
    }
}

fn cap(s: &mut Scene, r: [f32; 4], top: f32) {
    let wider = |d: f32| [r[0] - d, r[1] - d, r[2] + d, r[3] + d];
    cube_on(s, WHITE, wider(0.06), [top - 0.12, top]);
    for [u, v] in [
        [r[0] + 0.1, r[1] + 0.1],
        [r[2] - 0.1, r[1] + 0.1],
        [r[0] + 0.1, r[3] - 0.1],
        [r[2] - 0.1, r[3] - 0.1],
    ] {
        cube_on(s, WHITE, [u - 0.09, v - 0.09, u + 0.09, v + 0.09], [top, top + 0.22]);
    }
    cube_on(s, WHITE, wider(0.06), [top + 0.22, top + 0.3]);
    cube_on(s, BLACK, wider(-0.12), [top, top + 0.012]);
}

/// The boards under the eaves, and the vents in the gables.
fn cornices(s: &mut Scene) {
    for (f, u, y) in [
        (SITE.facing(2.6), [0.7, 14.3], 61.42),
        (SITE.behind(8.3), [-14.3, -10.2], 61.42),
        (SITE.behind(8.3), [-5.8, -0.7], 61.42),
        (SITE.left(1.9), [-16.9, -8.4], 58.2),
        (SITE.right(14.1), [8.4, 16.9], 58.2),
    ] {
        slab(s, WHITE, f, u, [y - 0.26, y], [0.0, 0.03]);
        slab(s, WHITE, f, u, [y - 0.08, y], [0.0, 0.14]);
    }
    for (f, c, y) in [
        (SITE.left(0.7), -4.1, 61.75),
        (SITE.left(0.7), -6.8, 61.75),
        (SITE.right(14.3), 4.1, 61.75),
        (SITE.right(14.3), 6.8, 61.75),
        (SITE.behind(16.9), -8.0, 61.7),
        (SITE.behind(21.4), -4.25, 59.1),
    ] {
        slab(s, WHITE, f, [c - 0.2, c + 0.2], [y - 0.2, y + 0.2], [0.0, 0.03]);
        slab(
            s,
            C(0x25282a),
            f,
            [c - 0.15, c + 0.15],
            [y - 0.15, y + 0.15],
            [0.0, 0.042],
        );
        for i in 0..4 {
            slab(
                s,
                WHITE,
                f,
                [c - 0.15, c + 0.15],
                [y - 0.13 + 0.075 * i as f32, y - 0.095 + 0.075 * i as f32],
                [0.03, 0.06],
            );
        }
    }
}

const PLASTER: Ink = C(0xe2ded2);
/// The boards of the upper hall's ceiling, which were dark.
const DARK: Ink = C(0x6f7f7a);
/// The ceilings: the inside of the room, its height, whether it has a moulding, and whether it is of boards.
const ROOMS: [([f32; 4], f32, bool, bool, Ink); 16] = [
    ([0.86, 2.76, 5.78, 8.18], CEIL, true, false, PLASTER),
    ([5.9, 2.76, 9.1, 8.18], CEIL, true, false, PLASTER),
    ([9.22, 2.76, 14.14, 8.18], CEIL, true, false, PLASTER),
    ([2.06, 8.3, 5.78, 12.78], CEIL, true, false, PLASTER),
    ([5.9, 8.3, 9.1, 12.78], CEIL, true, false, PLASTER),
    ([9.22, 8.3, 13.94, 12.78], CEIL, true, false, PLASTER),
    ([2.06, 12.9, 6.86, 16.78], CEIL, false, false, PLASTER),
    ([6.98, 12.9, 9.1, 16.78], CEIL, false, false, PLASTER),
    ([9.22, 12.9, 13.94, 16.78], CEIL, false, false, PLASTER),
    ([5.6, 16.9, 14.14, 21.24], 57.4, false, false, PLASTER),
    ([3.06, 16.9, 5.48, 21.24], 57.4, false, false, PLASTER),
    ([0.86, 2.76, 5.78, 8.14], HIGH, false, true, PLASTER),
    ([5.9, 2.76, 9.1, 8.14], HIGH, true, true, DARK),
    ([9.22, 2.76, 14.14, 8.14], HIGH, false, true, PLASTER),
    ([5.98, 8.14, 9.06, 9.5], 60.5, false, true, DARK),
    ([5.0, 9.62, 11.0, 16.74], 60.5, false, true, PLASTER),
];

fn ceilings(s: &mut Scene) {
    for ([u0, v0, u1, v1], y, rich, boards, ink) in ROOMS {
        // The stair goes up through the ceiling of the hall.
        let parts: Vec<[f32; 4]> = if y == CEIL && u0 == 5.9 && v0 < 3.0 {
            vec![
                [u0 - 0.05, v0 - 0.05, 7.06, 4.1],
                [7.06, v0 - 0.05, u1 + 0.05, v1 + 0.05],
            ]
        } else {
            vec![[u0 - 0.05, v0 - 0.05, u1 + 0.05, v1 + 0.05]]
        };
        for [a, b, c, d] in parts {
            SITE.level(s, ink, &[[a, b], [c, b], [c, d], [a, d]], y - 0.004, false);
        }
        if boards {
            let mut v = v0 + 0.25;
            while v < v1 {
                SITE.level(
                    s,
                    C(0x55605c),
                    &[[u0, v], [u1, v], [u1, v + 0.006], [u0, v + 0.006]],
                    y - 0.016,
                    false,
                );
                v += 0.25;
            }
        }
        if !rich {
            continue;
        }
        let well = y == CEIL && u0 == 5.9 && v0 < 3.0;
        for (f, [a, b]) in [
            (SITE.behind(v0), [-u1, -u0]),
            (SITE.facing(v1), [if well { 7.1 } else { u0 }, u1]),
            (SITE.right(u0), [v0, if well { 4.1 } else { v1 }]),
            (SITE.left(u1), [-v1, -v0]),
        ] {
            for (low, high, out) in [(0.2, 0.12, 0.03), (0.12, 0.05, 0.08), (0.05, 0.004, 0.14)] {
                slab(s, WHITE, f, [a, b], [y - low, y - high], [-0.01, out]);
            }
        }
    }
    // The sloping ceilings under the roof, on both sides of each dormer, and the flat ones in the dormers.
    let (v0, v1) = (9.6, 16.76);
    for side in [1.0f32, -1.0] {
        let u = |u: f32| if side > 0.0 { u } else { 2.0 * MIDDLE - u };
        for [a, b] in [[v0, DORMER[0] + 0.12], [DORMER[1] - 0.12, v1]] {
            let c = [
                SITE.p3(u(KNEE[0] - 0.02), 59.68, a),
                SITE.p3(u(KNEE[0] - 0.02), 59.68, b),
                SITE.p3(u(5.02), 60.5, b),
                SITE.p3(u(5.02), 60.5, a),
            ];
            sheet3(s, PLASTER, &c, SITE.p3(8.0, 50.0, 13.6));
        }
        let (a, b) = (u(3.1).min(u(5.03)), u(3.1).max(u(5.03)));
        SITE.level(
            s,
            PLASTER,
            &[
                [a, DORMER[0] + 0.08],
                [b, DORMER[0] + 0.08],
                [b, DORMER[1] - 0.08],
                [a, DORMER[1] - 0.08],
            ],
            60.496,
            false,
        );
    }
}
