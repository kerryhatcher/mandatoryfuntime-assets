//! The walls: grooved marble below, smooth marble above, and the cornice and parapet that go all the way round.

use super::*;

/// One wall: where it is, the ends of it, whether its far end is an outer corner, and its windows from left to right.
struct Side {
    f: Face,
    ends: [f32; 2],
    outer: bool,
    windows: Vec<f32>,
}

fn sides() -> [Side; 8] {
    let bays = |from: f32, to: f32, n: usize| -> Vec<f32> {
        (0..n)
            .map(|i| from + (to - from) * (i as f32 + 0.5) / n as f32)
            .collect()
    };
    let north = Face::new(Vec3::new(0.0, 0.0, NORTH), Vec3::NEG_Z);
    [
        Side {
            f: south(SOUTH),
            ends: [WEST, EAST],
            outer: true,
            windows: vec![MIDDLE - 12.95, MIDDLE + 12.95],
        },
        Side {
            f: east(EAST),
            ends: [-SOUTH, -BEND],
            outer: false,
            windows: bays(-SOUTH, -BEND, 5),
        },
        Side {
            f: south(BEND),
            ends: [EAST, WING_EAST],
            outer: true,
            windows: vec![EAST + 3.4, WING_EAST - 3.2],
        },
        Side {
            f: east(WING_EAST),
            ends: [-BEND, -NORTH],
            outer: true,
            windows: bays(-BEND, -NORTH, 3),
        },
        Side {
            f: north,
            ends: [-WING_EAST, -WING_WEST],
            outer: true,
            windows: bays(-WING_EAST, -WING_WEST, 11),
        },
        Side {
            f: west(WING_WEST),
            ends: [NORTH, BEND],
            outer: true,
            windows: bays(NORTH, BEND, 3),
        },
        Side {
            f: south(BEND),
            ends: [WING_WEST, WEST],
            outer: false,
            windows: vec![WING_WEST + 3.2, WEST - 3.4],
        },
        Side {
            f: west(WEST),
            ends: [BEND, SOUTH],
            outer: true,
            windows: bays(BEND, SOUTH, 5),
        },
    ]
}

pub fn draw(s: &mut Scene) {
    for (i, side) in sides().iter().enumerate() {
        let &Side {
            f,
            ends,
            outer,
            ref windows,
        } = side;
        cornice(s, f, ends, outer);
        parapet(s, f, ends, windows, i == 0);
        if i == 4 {
            back(s, f, ends, windows);
            continue;
        }
        // The loading dock hides the first floor of the east part of the wing.
        let dock = i == 2;
        let holes: Vec<f32> = if dock { Vec::new() } else { windows.clone() };
        grooves(s, f, ends, if dock { 2.3 } else { SILL }, &holes);
        belts(s, f, ends, outer);
        for (n, &u) in windows.iter().enumerate() {
            let door = i == 7 && n == 2;
            if door {
                side_door(s, f, u);
            } else if !dock {
                low_window(s, f, u);
            }
            // Along the sides the heads of the windows are round and pointed by turns.
            tall_window(s, f, u, matches!(i, 1 | 7) && n % 2 == 0);
            small_window(s, f, u);
        }
    }
    dock(s);
}

/// Courses of marble with a deep groove between them, cut away round the windows.
pub fn grooves(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], foot: f32, holes: &[f32]) {
    let rows = ((BELT - foot) / 0.53).round() as usize;
    let tall = (BELT - foot) / rows as f32;
    slab(s, JOINT, f, [u0, u1], [foot, BELT], [0.0, 0.012]);
    for row in 0..rows {
        let (low, high) = (foot + row as f32 * tall + 0.03, foot + (row + 1) as f32 * tall - 0.03);
        let gap = if high < -0.75 {
            0.0
        } else if low < 2.4 {
            1.0
        } else if low < 3.2 {
            1.45
        } else {
            0.0
        };
        // A door cuts the lowest course as well.
        let gap = |u: f32| {
            if gap == 0.0 && high < 0.0 && is_door(f, u) {
                1.0
            } else {
                gap
            }
        };
        let mut from = u0;
        let mut piece = |a: f32, b: f32| {
            if b - a > 0.05 {
                slab(
                    s,
                    if (row * 7 + (a * 3.0) as usize) % 5 == 0 {
                        VEIN
                    } else {
                        MARBLE
                    },
                    f,
                    [a, b],
                    [low, high],
                    [0.0, 0.07],
                );
            }
        };
        for &u in holes.iter().filter(|&&u| gap(u) > 0.0) {
            piece(from, u - gap(u));
            from = u + gap(u);
        }
        piece(from, u1);
    }
}

fn is_door(f: Face, u: f32) -> bool {
    (f.out == Vec3::NEG_X && (u - SIDE_DOOR).abs() < 0.1) || (f.out == Vec3::Z && (u - MIDDLE).abs() < 0.1)
}

pub fn belts(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], outer: bool) {
    for (paint, v, d) in [
        (GRANITE, [FOOT, -1.15], 0.08),
        (MARBLE, [-1.15, SILL - 0.03], 0.08),
        (MARBLE, [BELT, BELT + 0.22], 0.12),
        (MARBLE, [BELT + 0.22, BELT + 0.4], 0.2),
        (MARBLE, [4.72, 4.92], 0.06),
        (MARBLE, [13.42, 13.62], 0.09),
    ] {
        slab(s, paint, f, [u0, u1 + if outer { d } else { 0.0 }], v, [0.0, d]);
    }
}

pub fn cornice(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], outer: bool) {
    let mut shelf = |v: [f32; 2], d: f32| slab(s, MARBLE, f, [u0, u1 + if outer { d } else { 0.0 }], v, [0.0, d]);
    shelf([14.12, 14.3], 0.16);
    shelf([14.52, 14.66], 0.42);
    shelf([14.66, 14.95], 0.66);
    shelf([14.95, TOP + 0.02], 0.8);
    let count = ((u1 - u0) / 0.34) as usize;
    let step = (u1 - u0) / count as f32;
    slab(s, JOINT, f, [u0, u1], [14.3, 14.52], [0.0, 0.1]);
    for i in 0..count {
        let u = u0 + (i as f32 + 0.5) * step;
        slab(s, MARBLE, f, [u - 0.1, u + 0.1], [14.3, 14.52], [0.1, 0.3]);
    }
}

/// The parapet has balusters over each window and is solid between them.
fn parapet(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], windows: &[f32], front: bool) {
    let d = [-0.5, -0.06];
    let (low, high) = (TOP + 0.3, 16.2);
    slab(
        s,
        MARBLE,
        f,
        [u0 + 0.06, u1 - 0.06],
        [TOP - 0.05, low],
        [d[0] - 0.05, d[1] + 0.03],
    );
    slab(
        s,
        MARBLE,
        f,
        [u0 + 0.06, u1 - 0.06],
        [high, high + 0.2],
        [d[0] - 0.08, d[1] + 0.05],
    );
    let mut from = u0 + 0.1;
    for &u in windows {
        slab(s, MARBLE, f, [from, u - 1.15], [low, high], d);
        balusters(s, f, [u - 1.15, u + 1.15], [low, high], -0.28);
        from = u + 1.15;
        if front && u < MIDDLE {
            // Beside the pediment the parapet is a step higher.
            for way in [-1.0, 1.0] {
                let (a, b) = (MIDDLE + way * 6.0, MIDDLE + way * HALF);
                slab(s, MARBLE, f, [a.min(b), a.max(b)], [TOP, 16.85], [-0.62, 0.0]);
                slab(
                    s,
                    MARBLE,
                    f,
                    [a.min(b) - 0.05, a.max(b) + 0.05],
                    [16.85, 17.05],
                    [-0.68, 0.08],
                );
            }
        }
    }
    slab(s, MARBLE, f, [from, u1 - 0.1], [low, high], d);
}

/// The wedges of stone over an opening in the first floor.
fn wedges(s: &mut Scene, f: Face, u: f32) {
    for i in -3..=3i32 {
        let t = i as f32;
        let key = i == 0;
        let (low, high) = (2.36 + 0.36 * (1.0 - (t / 3.5).powi(2)), if key { 3.62 } else { 3.2 });
        let (a, b) = (u + t * 0.28, u + t * 0.4);
        prism(
            s,
            if i % 2 == 0 { MARBLE } else { VEIN },
            f,
            &[[a - 0.125, low], [a + 0.125, low], [b + 0.18, high], [b - 0.18, high]],
            [0.0, if key { 0.17 } else { 0.09 }],
        );
    }
}

fn head(u: f32, half: f32, foot: f32) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(
            (0..=8)
                .map(|i| i as f32 / 4.0 - 1.0)
                .map(|t| [u + half * t, 2.36 + 0.36 * (1.0 - t * t)]),
        )
        .chain([[u + half, foot]])
        .collect()
}

pub fn low_window(s: &mut Scene, f: Face, u: f32) {
    poly(s, BRONZE, f, &head(u, 0.98, -0.6), 0.02);
    for way in [-1.0, 1.0] {
        let part = |a: f32, b: f32| [(u + way * a).min(u + way * b), (u + way * a).max(u + way * b)];
        panel(s, M(Mat::Glass), f, part(0.06, 0.84), [-0.48, 0.62], 0.035);
        panel(s, M(Mat::Glass), f, part(0.06, 0.84), [0.7, 1.62], 0.035);
        panel(s, M(Mat::Glass), f, part(0.06, 0.84), [1.8, 2.36], 0.035);
    }
    slab(s, BRONZE, f, [u - 0.98, u + 0.98], [1.64, 1.77], [0.02, 0.06]);
    slab(s, MARBLE, f, [u - 1.15, u + 1.15], [-0.78, -0.6], [0.0, 0.08]);
    wedges(s, f, u);
}

/// A pair of doors with glass, under a light.
pub fn doorway(s: &mut Scene, f: Face, u: f32) {
    poly(s, BRONZE, f, &head(u, 0.98, SILL), 0.02);
    panel(s, M(Mat::Glass), f, [u - 0.84, u + 0.84], [1.75, 2.34], 0.035);
    slab(s, BRONZE, f, [u - 0.98, u + 0.98], [1.42, 1.62], [0.02, 0.07]);
    for way in [-1.0, 1.0] {
        let middle = u + way * 0.42;
        slab(
            s,
            C(0x564d40),
            f,
            [middle - 0.39, middle + 0.39],
            [SILL, 1.4],
            [0.02, 0.05],
        );
        panel(s, M(Mat::Glass), f, [middle - 0.27, middle + 0.27], [-0.3, 1.2], 0.055);
        slab(
            s,
            C(0xb59a5b),
            f,
            [u + way * 0.09 - 0.015, u + way * 0.09 + 0.015],
            [-0.1, 0.3],
            [0.05, 0.08],
        );
    }
    wedges(s, f, u);
}

fn side_door(s: &mut Scene, f: Face, u: f32) {
    doorway(s, f, u);
    // A small balcony over the door.
    slab(
        s,
        MARBLE,
        f,
        [u - 1.35, u + 1.35],
        [BELT + 0.2, BELT + 0.45],
        [0.0, 0.75],
    );
    for way in [-1.0, 1.0] {
        slab(
            s,
            MARBLE,
            f,
            [u + way * 1.05 - 0.14, u + way * 1.05 + 0.14],
            [3.3, BELT + 0.2],
            [0.0, 0.5],
        );
        slab(
            s,
            MARBLE,
            f,
            [u + way * 1.2 - 0.13, u + way * 1.2 + 0.13],
            [BELT + 0.45, 5.05],
            [0.45, 0.71],
        );
    }
    balusters(s, f, [u - 1.05, u + 1.05], [BELT + 0.45, 4.9], 0.58);
    slab(s, MARBLE, f, [u - 1.3, u + 1.3], [4.9, 5.08], [0.44, 0.73]);
}

fn sash(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        MARBLE,
        f,
        [u - half - 0.24, u + half + 0.24],
        [foot - 0.05, top + 0.24],
        [0.0, 0.07],
    );
    slab(s, BRONZE, f, [u - half, u + half], [foot, top], [0.07, 0.085]);
    let middle = (foot + top) / 2.0;
    for [a, b] in [[foot + 0.07, middle - 0.04], [middle + 0.04, top - 0.07]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.07, u + half - 0.07], [a, b], 0.1);
    }
}

fn tall_window(s: &mut Scene, f: Face, u: f32, round: bool) {
    sash(s, f, u, 0.75, [5.25, 8.3]);
    slab(s, MARBLE, f, [u - 1.15, u + 1.15], [5.0, 5.2], [0.0, 0.2]);
    slab(s, MARBLE, f, [u - 1.0, u + 1.0], [8.54, 8.82], [0.0, 0.12]);
    slab(s, MARBLE, f, [u - 1.28, u + 1.28], [8.82, 8.97], [0.0, 0.36]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            MARBLE,
            f,
            [u + way * 1.1 - 0.1, u + way * 1.1 + 0.1],
            [8.2, 8.82],
            [0.0, 0.24],
        );
    }
    let line = |more: f32| -> Vec<[f32; 2]> {
        let steps = if round { 10 } else { 2 };
        (0..=steps)
            .map(|i| i as f32 / steps as f32 * 2.0 - 1.0)
            .map(|t| {
                [
                    u + 1.28 * t,
                    8.97 + more + 0.58 * if round { 1.0 - t * t } else { 1.0 - t.abs() },
                ]
            })
            .collect()
    };
    poly(s, VEIN, f, &line(0.0), 0.1);
    band(s, MARBLE, f, &line(0.0), &line(0.16), [0.0, 0.36]);
}

fn small_window(s: &mut Scene, f: Face, u: f32) {
    sash(s, f, u, 0.65, [10.75, 12.5]);
    slab(s, MARBLE, f, [u - 1.0, u + 1.0], [10.45, 10.64], [0.0, 0.14]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            MARBLE,
            f,
            [u + way * 0.96 - 0.09, u + way * 0.96 + 0.09],
            [12.3, 12.74],
            [0.0, 0.07],
        );
    }
}

/// The back is cream glazed brick with plain windows.
fn back(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], windows: &[f32]) {
    slab(s, CREAM, f, [u0, u1], [FOOT, 14.12], [0.0, 0.05]);
    slab(s, GRANITE, f, [u0, u1 + 0.12], [FOOT, -1.15], [0.05, 0.12]);
    slab(s, MARBLE, f, [u0, u1 + 0.12], [BELT, BELT + 0.3], [0.05, 0.12]);
    for &u in windows {
        for [foot, top] in [[-0.4, 2.6], [5.25, 8.3], [10.75, 12.5]] {
            slab(s, BRONZE, f, [u - 0.7, u + 0.7], [foot, top], [0.05, 0.08]);
            let middle = (foot + top) / 2.0;
            for [a, b] in [[foot + 0.07, middle - 0.04], [middle + 0.04, top - 0.07]] {
                panel(s, M(Mat::Glass), f, [u - 0.63, u + 0.63], [a, b], 0.095);
            }
            slab(s, MARBLE, f, [u - 0.85, u + 0.85], [foot - 0.18, foot], [0.05, 0.12]);
        }
    }
}

fn dock(s: &mut Scene) {
    let [x0, z0, x1, z1] = DOCK;
    let f = south(z1);
    cube(s, C(0x9d9f9e), [x0, x1 + 0.1], [2.15, 2.3], [z0 - 0.1, z1 + 0.1]);
    slab(s, BLACK, f, [x0, x1 + 0.12], [1.5, 2.12], [0.0, 0.12]);
    for u in [275.2, 279.4, 283.6] {
        slab(s, C(0x8f8d84), f, [u - 1.5, u + 1.5], [FOOT, 1.0], [0.0, 0.05]);
        for i in 0..7 {
            let v = -2.4 + i as f32 * 0.48;
            slab(s, C(0x77756d), f, [u - 1.5, u + 1.5], [v, v + 0.04], [0.05, 0.065]);
        }
    }
}
