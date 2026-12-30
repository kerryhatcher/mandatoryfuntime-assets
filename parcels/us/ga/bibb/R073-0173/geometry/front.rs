//! The part with the columns on Mulberry Street: a grooved first floor, four pairs of columns, and a pediment.

use super::walls::{cornice, doorway, grooves, low_window};
use super::*;

/// The columns, from the middle, and the tall windows behind them.
const COLUMNS: [f32; 4] = [2.05, 3.35, 7.4, 8.7];
const WINDOWS: [f32; 3] = [MIDDLE - 5.38, MIDDLE, MIDDLE + 5.38];
const LINE: f32 = -75.58;
const STAND: f32 = BELT + 0.4;
const BASE: f32 = 5.1;
const BEAM: f32 = 12.7;
const PEAK: f32 = 18.25;

pub fn draw(s: &mut Scene) {
    let f = south(PORTICO);
    let ends = [MIDDLE - HALF, MIDDLE + HALF];
    grooves(s, f, ends, SILL, &WINDOWS);
    belts_below(s, f, ends);
    low_window(s, f, WINDOWS[0]);
    doorway(s, f, WINDOWS[1]);
    low_window(s, f, WINDOWS[2]);
    for u in [-3.0, 3.0] {
        slab(
            s,
            VEIN,
            f,
            [MIDDLE + u - 0.36, MIDDLE + u + 0.36],
            [2.75, 3.95],
            [0.07, 0.2],
        );
        ring(s, MARBLE, f, [MIDDLE + u, 3.4], 0.14, 0.24, [0.2, 0.26]);
    }
    for (u, paint) in [(-1.95, C(0x57462f)), (2.0, C(0x8a7a52))] {
        slab(
            s,
            paint,
            f,
            [MIDDLE + u - 0.4, MIDDLE + u + 0.4],
            [-0.6, -0.15],
            [0.07, 0.1],
        );
    }
    // The shelf the columns stand on.
    cube(
        s,
        MARBLE,
        [ends[0], ends[1]],
        [STAND - 0.05, STAND + 0.02],
        [SOUTH, PORTICO],
    );
    for way in [-1.0, 1.0] {
        for pair in COLUMNS.chunks(2) {
            let (a, b) = (MIDDLE + way * (pair[0] - 0.62), MIDDLE + way * (pair[1] + 0.62));
            cube(s, MARBLE, [a.min(b), a.max(b)], [STAND, BASE], [SOUTH, PORTICO - 0.02]);
            for &u in pair {
                column(s, MIDDLE + way * u);
            }
        }
    }
    let behind = south(SOUTH);
    for u in WINDOWS {
        balusters(s, f, [u - 1.4, u + 1.4], [STAND + 0.12, BASE - 0.2], -0.3);
        slab(s, MARBLE, f, [u - 1.42, u + 1.42], [BASE - 0.2, BASE], [-0.46, -0.14]);
        slab(
            s,
            MARBLE,
            f,
            [u - 1.42, u + 1.42],
            [STAND, STAND + 0.12],
            [-0.44, -0.16],
        );
        great_window(s, behind, u);
    }
    top(s, f, ends);
}

fn belts_below(s: &mut Scene, f: Face, ends: [f32; 2]) {
    // The three lowest belts only: the rest is behind the columns.
    for (paint, v, d) in [
        (GRANITE, [FOOT, -1.15], 0.08),
        (MARBLE, [-1.15, SILL - 0.03], 0.08),
        (MARBLE, [BELT, BELT + 0.22], 0.12),
        (MARBLE, [BELT + 0.22, STAND], 0.2),
    ] {
        slab(s, paint, f, [ends[0] - d, ends[1] + d], v, [0.0, d]);
        for (face, u) in [(west(ends[0]), [SOUTH, PORTICO]), (east(ends[1]), [-PORTICO, -SOUTH])] {
            slab(s, paint, face, u, v, [0.0, d]);
        }
    }
    for (face, u) in [(west(ends[0]), [SOUTH, PORTICO]), (east(ends[1]), [-PORTICO, -SOUTH])] {
        grooves(s, face, u, SILL, &[]);
    }
}

fn column(s: &mut Scene, x: f32) {
    let at = [x, LINE];
    cube(
        s,
        MARBLE,
        [x - 0.56, x + 0.56],
        [BASE, BASE + 0.16],
        [LINE - 0.56, LINE + 0.54],
    );
    lathe(
        s,
        MARBLE,
        at,
        &[
            (BASE + 0.16, 0.54),
            (BASE + 0.3, 0.54),
            (BASE + 0.34, 0.47),
            (BASE + 0.44, 0.5),
            (BASE + 0.5, 0.45),
            (8.0, 0.44),
            (BEAM - 0.55, 0.38),
            (BEAM - 0.5, 0.42),
            (BEAM - 0.3, 0.46),
        ],
        18,
        0.0,
    );
    // The scrolls at the head.
    let f = south(LINE);
    slab(
        s,
        MARBLE,
        f,
        [x - 0.42, x + 0.42],
        [BEAM - 0.36, BEAM - 0.1],
        [-0.4, 0.42],
    );
    for way in [-1.0, 1.0] {
        ring(s, MARBLE, f, [x + way * 0.43, BEAM - 0.33], 0.08, 0.2, [-0.42, 0.45]);
        disc(s, VEIN, f, [x + way * 0.43, BEAM - 0.33], 0.08, 0.38);
    }
    cube(
        s,
        MARBLE,
        [x - 0.54, x + 0.54],
        [BEAM - 0.1, BEAM],
        [LINE - 0.5, LINE + 0.52],
    );
}

/// A window nearly five metres high with a round head, a keystone, and a carved panel over it.
fn great_window(s: &mut Scene, f: Face, u: f32) {
    let (foot, spring, half) = (5.1, 8.9, 1.13);
    let line = |more: f32| -> Vec<[f32; 2]> {
        [[u - half - more, foot]]
            .into_iter()
            .chain(arch(u, half + more, spring, half + more, 14))
            .chain([[u + half + more, foot]])
            .collect()
    };
    poly(s, M(Mat::Glass), f, &line(0.0), 0.04);
    band(s, BRONZE, f, &line(-0.14), &line(0.0), [0.0, 0.1]);
    band(s, MARBLE, f, &line(0.0), &line(0.3), [0.0, 0.14]);
    slab(s, BRONZE, f, [u - half, u + half], [spring - 0.2, spring], [0.04, 0.12]);
    for t in [-0.5, 0.5] {
        slab(
            s,
            BRONZE,
            f,
            [u + t - 0.05, u + t + 0.05],
            [foot, spring - 0.2],
            [0.04, 0.09],
        );
    }
    for i in 1..5 {
        let v = foot + i as f32 * 0.72;
        slab(
            s,
            BRONZE,
            f,
            [u - half, u + half],
            [v - 0.025, v + 0.025],
            [0.04, 0.075],
        );
    }
    // The bars of the fan.
    for i in 1..6 {
        let a = std::f32::consts::PI * i as f32 / 6.0;
        bar(
            s,
            BRONZE,
            f,
            [u + 0.35 * a.cos(), spring + 0.35 * a.sin()],
            [u + 1.03 * a.cos(), spring + 1.03 * a.sin()],
            0.05,
            [0.04, 0.08],
        );
    }
    let small: Vec<[f32; 2]> = arch(u, 0.38, spring, 0.38, 8);
    let smaller: Vec<[f32; 2]> = arch(u, 0.3, spring, 0.3, 8);
    band(s, BRONZE, f, &smaller, &small, [0.04, 0.09]);
    prism(
        s,
        MARBLE,
        f,
        &[[u - 0.15, 9.95], [u + 0.15, 9.95], [u + 0.26, 10.6], [u - 0.26, 10.6]],
        [0.0, 0.3],
    );
    slab(s, MARBLE, f, [u - 1.3, u + 1.3], [10.85, 12.05], [0.0, 0.08]);
    slab(s, JOINT, f, [u - 1.14, u + 1.14], [11.0, 11.9], [0.08, 0.1]);
    // Swags between knots.
    for way in [-1.0, 1.0] {
        ring(s, MARBLE, f, [u + way * 0.92, 11.6], 0.06, 0.16, [0.1, 0.16]);
        let points: Vec<[f32; 2]> = (0..=6)
            .map(|i| i as f32 / 6.0)
            .map(|t| {
                [
                    u + way * (0.8 - 0.62 * t),
                    11.62 - 0.36 * (1.0 - (2.0 * t - 1.0).powi(2)),
                ]
            })
            .collect();
        for pair in points.windows(2) {
            bar(s, MARBLE, f, pair[0], pair[1], 0.13, [0.1, 0.17]);
        }
    }
    ring(s, MARBLE, f, [u, 11.5], 0.08, 0.2, [0.1, 0.18]);
}

/// The beam over the columns, and the pediment.
fn top(s: &mut Scene, f: Face, ends: [f32; 2]) {
    cube(s, MARBLE, ends, [BEAM, TOP], [SOUTH, PORTICO]);
    slab(
        s,
        MARBLE,
        f,
        [ends[0] - 0.06, ends[1] + 0.06],
        [13.05, 13.2],
        [0.0, 0.06],
    );
    cornice(s, f, [ends[0] - 0.02, ends[1]], true);
    for (face, u) in [(west(ends[0]), [SOUTH, PORTICO]), (east(ends[1]), [-PORTICO, -SOUTH])] {
        cornice(s, face, u, face.out == Vec3::NEG_X);
    }
    let wide = HALF + 0.8;
    let rise = PEAK - TOP;
    prism(
        s,
        VEIN,
        f,
        &[
            [MIDDLE - wide + 0.3, TOP],
            [MIDDLE + wide - 0.3, TOP],
            [MIDDLE, PEAK - 0.12],
        ],
        [-0.5, 0.0],
    );
    for way in [-1.0, 1.0] {
        let end = [MIDDLE + way * wide, TOP + 0.1];
        bar(s, MARBLE, f, end, [MIDDLE, PEAK + 0.05], 0.3, [-0.5, 0.8]);
        bar(
            s,
            MARBLE,
            f,
            [end[0] - way * 0.8, end[1] - 0.05],
            [MIDDLE, PEAK - 0.22],
            0.22,
            [-0.02, 0.42],
        );
        // Small blocks under the slope, as under the cornice.
        for i in 3..26 {
            let t = i as f32 / 27.0;
            let u = MIDDLE + way * wide * (1.0 - t);
            slab(
                s,
                MARBLE,
                f,
                [u - 0.09, u + 0.09],
                [TOP + rise * t - 0.52, TOP + rise * t - 0.32],
                [0.0, 0.26],
            );
        }
        // Scrolls of leaves that get smaller toward the corner.
        for (u, r) in [
            (1.35, 0.52),
            (2.35, 0.46),
            (3.25, 0.4),
            (4.05, 0.33),
            (4.75, 0.27),
            (5.35, 0.2),
        ] {
            let at = [MIDDLE + way * u, TOP + 0.12 + r];
            ring(s, MARBLE, f, at, r * 0.62, r, [0.0, 0.14]);
            ring(s, MARBLE, f, at, r * 0.12, r * 0.4, [0.0, 0.2]);
            bar(
                s,
                MARBLE,
                f,
                [at[0] - way * r, at[1] + r * 0.7],
                [at[0] + way * r * 1.4, at[1] - r * 0.6],
                0.1,
                [0.0, 0.17],
            );
        }
    }
    // The shield in its wreath.
    let at = [MIDDLE, TOP + 1.12];
    disc(s, C(0xbfc3c4), f, at, 0.55, 0.08);
    ring(s, MARBLE, f, at, 0.52, 0.7, [0.0, 0.2]);
    ring(s, VEIN, f, at, 0.7, 0.88, [0.0, 0.14]);
}
