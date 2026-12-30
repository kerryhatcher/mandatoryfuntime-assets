//! The roofs: one steep ridge along the house, gables across it at the front and the back, and the two chimneys.

use super::*;

const SHINGLE: Ink = C(0x2f2d30);
const CAP: Ink = C(0x8b9599);

/// The main ridge: where it runs, and how high.
pub const RIDGE: [f32; 2] = [3.35, 47.5];
/// How steep the main roof is to the front and to the back.
pub const FRONT: f32 = 1.12;
pub const REAR: f32 = 1.33;
/// Its ends, past the walls.
const ENDS: [f32; 2] = [-0.6, 15.0];

/// A gable across the main ridge: the middle, the height of its ridge, its slope, how far down it goes at its left and
/// right, and where its edge is.
pub struct Cross {
    pub u: f32,
    pub peak: f32,
    pub slope: f32,
    reach: [f32; 2],
    edge: f32,
}

pub const BRICK_GABLE: Cross = Cross {
    u: 4.95,
    peak: 46.2,
    slope: 1.3,
    reach: [2.0, 2.15],
    edge: -1.12,
};
pub const STAIR_GABLE: Cross = Cross {
    u: 11.6,
    peak: 46.05,
    slope: 1.3,
    reach: [2.4, 2.4],
    edge: -0.6,
};
pub const BACK_GABLE: Cross = Cross {
    u: 4.3,
    peak: 46.0,
    slope: 1.2,
    reach: [2.1, 1.5],
    edge: BACK - 0.3,
};
pub const WING_GABLE: Cross = Cross {
    u: 8.05,
    peak: 45.7,
    slope: 1.22,
    reach: [3.3, 2.05],
    edge: 9.4,
};
pub const PORCH_GABLE: Cross = Cross {
    u: PORCH,
    peak: 40.25,
    slope: 1.25,
    reach: [2.0, 2.0],
    edge: -2.5,
};

/// Where the main roof is at a height, on the front or the back.
fn main_at(y: f32, front: bool) -> f32 {
    if front {
        RIDGE[0] - (RIDGE[1] - y) / FRONT
    } else {
        RIDGE[0] + (RIDGE[1] - y) / REAR
    }
}

fn slope(s: &mut Scene, corners: &[[f32; 3]]) {
    SITE.slope(s, [SHINGLE, TRIM_SHADE], corners);
}

/// A strip of metal along a ridge or in a valley.
fn strip(s: &mut Scene, paint: Ink, a: [f32; 3], b: [f32; 3], wide: f32, up: f32) {
    let (a, b) = (SITE.p3(a[0], a[1] + up, a[2]), SITE.p3(b[0], b[1] + up, b[2]));
    let along = (b - a).normalize();
    let side = Vec3::new(-along.z, 0.0, along.x).normalize() * wide / 2.0;
    let top = up + 0.03;
    ink(s, paint, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            along,
            along.cross(side).normalize(),
            Vec3::new(a.distance(b), top, wide),
        )
    });
}

/// Its two slopes, back to where they meet the roof behind, with a board along each edge.
fn cross(s: &mut Scene, g: &Cross, back: impl Fn(f32) -> f32, f: Face, way: f32, boards: f32) {
    let ridge = [g.u, g.peak, back(g.peak)];
    for (side, reach) in [(-1.0, g.reach[0]), (1.0, g.reach[1])] {
        let (u, y) = (g.u + side * reach, g.peak - g.slope * reach);
        let mut corners = vec![[g.u, g.peak, g.edge], ridge, [u, y, back(y)]];
        // At its foot it may meet the other roof just behind its edge.
        if (back(y) - g.edge).abs() > 0.05 {
            corners.push([u, y, g.edge]);
        }
        slope(s, &corners);
        if boards > 0.0 {
            // `way` is 1 where the face counts as the house does, and -1 at the back.
            let drop = boards / 2.0 * (1.0 + g.slope * g.slope).sqrt();
            bar(
                s,
                TRIM,
                f,
                [way * g.u, g.peak - drop + 0.03],
                [way * u, y - drop + 0.03],
                boards,
                [-0.05, 0.015],
            );
        }
    }
    strip(s, CAP, [g.u, g.peak, g.edge], ridge, 0.16, 0.0);
}

pub fn draw(s: &mut Scene) {
    let [ridge, top] = RIDGE;
    let front = |v: f32| top - FRONT * (ridge - v);
    // The front: a deep eave left of the chimney, none at the brick gable, and a short one to the right.
    for (u, v) in [
        ([ENDS[0], 1.32], -1.7),
        ([1.32, TURN], FORE + 0.02),
        ([TURN, 9.3], -0.7),
        ([9.3, 13.9], 0.0),
        ([13.9, ENDS[1]], -0.7),
    ] {
        slope(
            s,
            &[
                [u[0], front(v), v],
                [u[1], front(v), v],
                [u[1], top, ridge],
                [u[0], top, ridge],
            ],
        );
        if v < 0.0 && v != FORE + 0.02 {
            SITE.cuboid(
                s,
                if u[0] < 1.0 { TRIM } else { C(0x2b2624) },
                u,
                [front(v) - 0.13, front(v) - 0.01],
                [v - 0.1, v + 0.02],
            );
        }
    }
    let rear = |v: f32| top - REAR * (v - ridge);
    for (u, v) in [
        ([ENDS[0], 2.1], 7.5),
        ([2.1, WING[0]], BACK - 0.33),
        ([WING[0], FAR_WING[0]], BACK),
        ([FAR_WING[0], ENDS[1]], 7.4),
    ] {
        slope(
            s,
            &[
                [u[0], rear(v), v],
                [u[1], rear(v), v],
                [u[1], top, ridge],
                [u[0], top, ridge],
            ],
        );
    }
    SITE.cuboid(
        s,
        TRIM,
        [ENDS[0], 2.0],
        [rear(7.5) - 0.13, rear(7.5) - 0.01],
        [7.48, 7.6],
    );
    strip(s, CAP, [ENDS[0], top, ridge], [ENDS[1], top, ridge], 0.22, 0.0);
    // Boards along the edges at both ends, on the ends of beams.
    for (f, way) in [(SITE.left(ENDS[0]), -1.0), (SITE.right(ENDS[1]), 1.0)] {
        for (foot, y) in [
            (
                if way < 0.0 { -1.7 } else { -0.7 },
                front(if way < 0.0 { -1.7 } else { -0.7 }),
            ),
            (7.45, rear(7.45)),
        ] {
            bar(
                s,
                TRIM,
                f,
                [way * ridge, top - 0.17],
                [way * foot, y - 0.17],
                0.3,
                [-0.05, 0.015],
            );
            for t in [0.36, 0.78] {
                let (v, y) = (ridge + (foot - ridge) * t, top + (y - top) * t - 0.42);
                slab(
                    s,
                    TRIM,
                    f,
                    [way * v - 0.1, way * v + 0.1],
                    [y - 0.1, y + 0.1],
                    [-0.6, 0.07],
                );
            }
        }
        slab(
            s,
            TRIM,
            f,
            [way * ridge - 0.09, way * ridge + 0.09],
            [top - 0.3, top + 0.12],
            [-0.06, 0.05],
        );
    }
    let street = |g: &Cross| SITE.facing(g.edge);
    cross(s, &BRICK_GABLE, |y| main_at(y, true), street(&BRICK_GABLE), 1.0, 0.24);
    cross(
        s,
        &STAIR_GABLE,
        |y| main_at(y, true).max(STAIR_GABLE.edge),
        street(&STAIR_GABLE),
        1.0,
        0.24,
    );
    cross(
        s,
        &BACK_GABLE,
        |y| main_at(y, false),
        SITE.behind(BACK_GABLE.edge),
        -1.0,
        0.0,
    );
    cross(
        s,
        &WING_GABLE,
        |y| main_at(y, false),
        SITE.behind(WING_GABLE.edge),
        -1.0,
        0.24,
    );
    cross(s, &PORCH_GABLE, |_| FORE, street(&PORCH_GABLE), 1.0, 0.24);

    // The far wing: a low hump behind its brick gable.
    let line = [
        [9.6, 43.2],
        [10.7, 43.3],
        [11.3, 44.0],
        [12.0, 43.7],
        [13.2, 42.45],
        [RIGHT + 0.4, 41.95],
    ];
    let end = FAR_WING[1] - 0.3;
    for w in line.windows(2) {
        let [[a, ya], [b, yb]] = [w[0], w[1]];
        slope(
            s,
            &[
                [a, ya, end],
                [b, yb, end],
                [b, yb, main_at(yb, false)],
                [a, ya, main_at(ya, false)],
            ],
        );
    }
    SITE.cuboid(s, TRIM, [9.5, 9.62], [43.07, 43.19], [WING[1] + 0.5, end]);
    SITE.cuboid(s, TRIM, [RIGHT + 0.38, RIGHT + 0.5], [41.82, 41.94], [7.6, end]);

    chimneys(s);
}

fn pot(s: &mut Scene, u: f32, v: f32, y: f32) {
    let clay = C(0x8d6f52);
    lathe(
        s,
        clay,
        SITE.at(u, v).into(),
        &[
            (y, 0.17),
            (y + 0.3, 0.14),
            (y + 0.34, 0.19),
            (y + 0.42, 0.19),
            (y + 0.5, 0.13),
        ],
        10,
        0.0,
    );
}

fn chimneys(s: &mut Scene) {
    // The tall one, in the plane of the front. Its shaft has piers with deep grooves between them.
    let ([u0, u1], [v0, v1]) = ([1.32, 3.28], [FORE, 0.45]);
    SITE.cuboid(s, BRICK, [u0, u1], [42.62, 44.3], [v0, v1]);
    SITE.cuboid(
        s,
        DARK_BRICK,
        [u0 + 0.16, u1 - 0.16],
        [44.3, 47.85],
        [v0 + 0.16, v1 - 0.16],
    );
    for i in 0..3 {
        let u = u0 + 0.04 + i as f32 * 0.7;
        let v = v0 + 0.04 + i as f32 * 0.455;
        let (us, vs) = ([u, u + 0.48], [v, v + 0.36]);
        for (y, more) in [([44.3, 47.75], 0.0), ([47.75, 47.9], 0.04)] {
            SITE.cuboid(s, BRICK, [us[0] - more, us[1] + more], y, [v0 + 0.03 - more, v0 + 0.17]);
            SITE.cuboid(s, BRICK, [us[0] - more, us[1] + more], y, [v1 - 0.17, v1 - 0.03 + more]);
            if i == 1 {
                SITE.cuboid(s, BRICK, [u0 + 0.03 - more, u0 + 0.17], y, [vs[0] - more, vs[1] + more]);
                SITE.cuboid(s, BRICK, [u1 - 0.17, u1 - 0.03 + more], y, [vs[0] - more, vs[1] + more]);
            }
        }
    }
    slab(
        s,
        C(0x2c2522),
        SITE.facing(FORE + 0.03),
        [2.13, 2.47],
        [46.2, 46.6],
        [0.0, 0.03],
    );
    for u in [1.9, 2.7] {
        pot(s, u, -0.2, 47.85);
    }
    // The iron stay from its back to the roof.
    let f = SITE.right(2.0);
    bar(s, IRON, f, [0.4, 46.75], [2.5, 46.5], 0.04, [-0.02, 0.02]);
    for [v, y] in [[1.25, 46.72], [1.45, 46.58], [1.6, 46.7]] {
        ring(s, IRON, f, [v, y], 0.06, 0.09, [-0.015, 0.015]);
    }
    // The wide one behind the ridge, with four pots.
    SITE.chimney(s, BRICK, [10.6, 4.85], [0.5, 0.75], [44.5, 47.75]);
    for v in [4.3, 4.65, 5.05, 5.4] {
        pot(s, 10.6, v, 47.75);
    }
}
