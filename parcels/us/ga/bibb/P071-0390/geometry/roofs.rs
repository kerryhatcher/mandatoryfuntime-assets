//! The roof, the lantern on it, the chimneys and the ceilings. Places are `[u, v]`.

use super::super::joseph_league_house::{Cover, shingles};
use super::*;

/// The eaves and the flat top of the roof, and their heights.
const EAVES: [f32; 4] = [-1.35, 1.05, 12.9, 29.05];
const TOP: [f32; 4] = [4.3, 9.4, 7.4, 20.6];
const LOW: f32 = 58.95;
const HIGH: f32 = 60.65;
/// The walls of the lantern.
pub const LANTERN: [f32; 4] = [3.75, 12.75, 7.75, 17.25];
const CROWN: f32 = 63.45;

fn slopes() -> [[[f32; 3]; 4]; 4] {
    let ([a, b, c, d], [e, f, g, h]) = (EAVES, TOP);
    [
        [[a, LOW, b], [c, LOW, b], [g, HIGH, f], [e, HIGH, f]],
        [[c, LOW, b], [c, LOW, d], [g, HIGH, h], [g, HIGH, f]],
        [[c, LOW, d], [a, LOW, d], [e, HIGH, h], [g, HIGH, h]],
        [[a, LOW, d], [a, LOW, b], [e, HIGH, f], [e, HIGH, h]],
    ]
}

/// The roofs of the front porch, as they fall away from the house: the wide one, then the middle one that stands forward.
fn low_roofs() -> [[[f32; 3]; 4]; 3] {
    [
        [
            [-0.97, 57.97, -2.83],
            [12.52, 57.97, -2.83],
            [12.52, 58.14, 1.52],
            [-0.97, 58.14, 1.52],
        ],
        [
            [3.52, 58.09, -4.39],
            [8.48, 58.09, -4.39],
            [8.48, 58.17, 1.5],
            [3.52, 58.17, 1.5],
        ],
        [
            [-0.25, 57.33, 31.05],
            [6.05, 57.33, 31.05],
            [6.05, 57.5, 28.6],
            [-0.25, 57.5, 28.6],
        ],
    ]
}

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([0.5, 3.5, 11.0, 26.5]), 59.9),
        (area(HOUSE), 59.1),
        (area(LANTERN), 63.7),
        (area([-0.9, -2.8, 12.4, 1.5]), 58.05),
        (area([3.6, -4.3, 8.4, -2.8]), 58.1),
        (area([-0.2, 28.6, 6.0, 31.0]), 57.4),
    ]
}

fn lid() -> [[f32; 3]; 4] {
    [
        [3.3, 63.72, 12.3],
        [8.2, 63.72, 12.3],
        [8.2, 63.72, 17.7],
        [3.3, 63.72, 17.7],
    ]
}

const COVER: Cover = Cover {
    inks: [C(0x6d6a66), C(0x75726d), C(0x65625e), C(0x7c7974)],
    line: C(0x45433f),
    soffit: WHITE,
    fascia: WHITE,
};

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(159);
    for slope in slopes() {
        shingles(
            s,
            slope.map(|[u, y, v]| SITE.p3(u, y, v)),
            &COVER,
            [false; 2],
            &mut dice,
        );
    }
    // The hips, the flat top, and the gutter.
    for (a, b) in [
        ([EAVES[0], EAVES[1]], [TOP[0], TOP[1]]),
        ([EAVES[2], EAVES[1]], [TOP[2], TOP[1]]),
        ([EAVES[2], EAVES[3]], [TOP[2], TOP[3]]),
        ([EAVES[0], EAVES[3]], [TOP[0], TOP[3]]),
    ] {
        beam(
            s,
            C(0x5d5a56),
            SITE.p3(a[0], LOW + 0.015, a[1]),
            SITE.p3(b[0], HIGH + 0.015, b[1]),
            [0.22, 0.03],
        );
    }
    cube_on(s, C(0x5f5c58), TOP, [HIGH - 0.1, HIGH + 0.03]);
    let [a, b, c, d] = EAVES;
    for (f, [from, to]) in [
        (SITE.facing(b), [a, c]),
        (SITE.behind(d), [-c, -a]),
        (SITE.left(a), [-d, -b]),
        (SITE.right(c), [b, d]),
    ] {
        slab(
            s,
            WHITE,
            f,
            [from - 0.09, to + 0.09],
            [LOW - 0.1, LOW + 0.02],
            [0.0, 0.1],
        );
    }
    for slope in low_roofs() {
        let c = slope.map(|[u, y, v]| SITE.p3(u, y, v));
        sheet3(s, C(0x5d6366), &c, c[0] + Vec3::Y * 500.0);
    }
    // Pipes from the gutter down the corners.
    for (u, v) in [(-0.98, 28.68), (12.53, 28.68), (-0.98, 9.9), (12.53, 20.8)] {
        drum(s, WHITE, at(u, v).to_array(), (52.4, 0.045), (58.8, 0.045), 8, 0.0);
    }
    lantern(s);
    chimneys(s);
    ceilings(s);
}

/// The lantern: shingles cut in steps, two windows on each side with a shutter between them, and the fret again.
fn lantern(s: &mut Scene) {
    let [u0, v0, u1, v1] = LANTERN;
    cube_on(s, WHITE, LANTERN, [59.4, CROWN]);
    let mut dice = Dice(1841);
    for (f, [a, b]) in [
        (SITE.facing(v0), [u0, u1]),
        (SITE.behind(v1), [-u1, -u0]),
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, v1]),
    ] {
        let mid = (a + b) / 2.0;
        let (low, high) = (61.0, 62.62);
        // The shingles: each other one hangs a little lower.
        let mut y = 60.3;
        while y < high {
            let count = ((b - a) / 0.13) as usize;
            for i in 0..count {
                let u = a + (b - a) * i as f32 / count as f32;
                let wide = (b - a) / count as f32;
                if y > low - 0.2 && (u + wide > mid - 1.22 && u < mid + 1.22) {
                    continue;
                }
                let drop = if i % 2 == 0 { 0.035 } else { 0.0 };
                slab(
                    s,
                    if dice.roll() < 0.5 { C(0xe6e4dc) } else { C(0xdcdad2) },
                    f,
                    [u + 0.004, u + wide - 0.004],
                    [y - drop, (y + 0.128).min(high)],
                    [-0.01, 0.022],
                );
            }
            y += 0.13;
        }
        slab(s, SHADE, f, [mid - 1.2, mid + 1.2], [low - 0.1, high], [0.0, 0.02]);
        slab(
            s,
            WHITE,
            f,
            [mid - 1.25, mid + 1.25],
            [low - 0.12, low - 0.03],
            [0.0, 0.09],
        );
        slab(
            s,
            C(0x66735f),
            f,
            [mid - 0.3, mid + 0.3],
            [low + 0.02, high - 0.04],
            [0.0, 0.045],
        );
        for i in 0..19 {
            let y = low + 0.05 + 0.08 * i as f32;
            slab(
                s,
                if i % 5 < 2 { C(0x9a5f58) } else { C(0x7c8a74) },
                f,
                [mid - 0.25, mid + 0.25],
                [y, y + 0.045],
                [0.0, 0.06],
            );
        }
        for c in [mid - 0.75, mid + 0.75] {
            slab(s, WHITE, f, [c - 0.4, c + 0.4], [low - 0.03, high], [0.0, 0.04]);
            slab(
                s,
                C(0x2b373d),
                f,
                [c - 0.32, c + 0.32],
                [low + 0.05, high - 0.08],
                [0.0, 0.052],
            );
            for (u, y) in [
                ([c - 0.32, c + 0.32], [61.79, 61.84]),
                ([c - 0.32, c + 0.32], [61.4, 61.42]),
                ([c - 0.32, c + 0.32], [62.2, 62.22]),
                ([c - 0.01, c + 0.01], [low + 0.05, high - 0.08]),
            ] {
                slab(s, WHITE, f, u, y, [0.04, 0.068]);
            }
        }
        for u in [a + 0.1, b - 0.1] {
            slab(s, WHITE, f, [u - 0.13, u + 0.13], [60.2, high], [-0.01, 0.045]);
        }
        slab(s, WHITE, f, [a - 0.07, b + 0.07], [high, high + 0.13], [-0.01, 0.07]);
        fret(s, WHITE, f, [a + 0.05, b - 0.05], [high + 0.2, high + 0.58], 0.035);
        slab(s, WHITE, f, [a - 0.2, b + 0.2], [CROWN - 0.12, CROWN], [-0.01, 0.2]);
    }
    let [[a, _, b], _, [c, _, d], _] = lid();
    cube_on(s, WHITE, [a, b, c, d], [CROWN, 63.68]);
    cube_on(s, C(0x5f5c58), [a + 0.03, b + 0.03, c - 0.03, d - 0.03], [63.68, 63.72]);
    cube_on(
        s,
        C(0x8f9496),
        [u0 - 0.1, v0 - 0.1, u1 + 0.1, v1 + 0.1],
        [60.1, HIGH + 0.12],
    );
}

/// The chimneys, by where they come out of the roof, with their tops.
const STACKS: [([f32; 2], f32); 7] = [
    ([-0.2, 4.5], 61.5),
    ([8.95, 7.0], 61.9),
    ([2.05, 13.05], 62.05),
    ([3.4, 22.5], 62.3),
    ([8.6, 22.6], 62.2),
    ([2.9, 27.8], 61.25),
    ([8.2, 27.9], 61.25),
];

fn chimneys(s: &mut Scene) {
    for ([u, v], top) in STACKS {
        let r = |d: f32| [u - 0.38 - d, v - 0.42 - d, u + 0.38 + d, v + 0.42 + d];
        cube_on(s, STUCCO, r(0.0), [58.6, top]);
        cube_on(s, WHITE, r(0.05), [top - 0.16, top + 0.02]);
        cube_on(s, BLACK, r(-0.12), [top, top + 0.03]);
        let foot =
            (HIGH - 0.2).min(LOW + 0.33 * (u + 1.35).min(12.9 - u).min((v - 1.05) * 0.62).min((29.05 - v) * 0.6));
        cube_on(s, C(0x8f9496), r(0.03), [foot - 0.3, foot + 0.2]);
    }
}

const PLASTER: Ink = C(0xe6e3d9);
/// The ceilings, and whether each has a moulding.
const ROOMS: [([f32; 4], bool); 15] = [
    ([-0.55, 1.85, 4.6, 7.25], true),
    ([4.72, 1.85, 7.33, 13.18], true),
    ([7.45, 1.85, 12.1, 7.05], true),
    ([-0.55, 7.37, 4.6, 13.18], true),
    ([7.45, 7.17, 12.1, 9.7], true),
    ([7.45, 9.82, 9.5, 13.18], false),
    ([9.62, 9.82, 12.1, 20.2], false),
    ([-0.55, 13.3, 9.5, 16.7], true),
    ([-0.55, 16.82, 4.6, 22.4], true),
    ([4.72, 16.82, 6.3, 28.25], false),
    ([6.42, 16.82, 9.5, 22.4], true),
    ([9.62, 20.32, 12.1, 22.4], false),
    ([-0.55, 22.52, 4.6, 28.25], false),
    ([6.42, 22.52, 12.1, 28.25], true),
    ([4.66, 13.18, 7.39, 13.3], false),
];

fn ceilings(s: &mut Scene) {
    for ([u0, v0, u1, v1], rich) in ROOMS {
        let over = 0.05;
        SITE.level(
            s,
            PLASTER,
            &[
                [u0 - over, v0 - over],
                [u1 + over, v0 - over],
                [u1 + over, v1 + over],
                [u0 - over, v1 + over],
            ],
            CEIL - 0.004,
            false,
        );
        if rich {
            for (f, [a, b]) in [
                (SITE.behind(v0), [-u1, -u0]),
                (SITE.facing(v1), [u0, u1]),
                (SITE.right(u0), [v0, v1]),
                (SITE.left(u1), [-v1, -v0]),
            ] {
                for (low, high, out) in [(0.26, 0.17, 0.03), (0.17, 0.07, 0.09), (0.07, 0.006, 0.17)] {
                    slab(s, WHITE, f, [a, b], [CEIL - low, CEIL - high], [-0.01, out]);
                }
            }
        }
    }
}
