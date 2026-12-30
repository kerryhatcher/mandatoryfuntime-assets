//! The roofs, the chimneys with the walls between them, and the ceilings with their mouldings. Places are `[u, v]`.

use super::super::joseph_league_house::{Cover, shingles};
use super::*;

/// A slope: its eave from one end to the other, and its ridge in the same order, as `[u, y, v]`.
type Slope = [[f32; 3]; 4];

fn slopes() -> Vec<(Slope, [bool; 2])> {
    let along = |[u0, u1]: [f32; 2], v: f32, y: f32, ridge: [f32; 2]| {
        [
            [u0, y, v],
            [u1, y, v],
            [u1, ridge[1], ridge[0]],
            [u0, ridge[1], ridge[0]],
        ]
    };
    // A link's roof runs further into the wing at its ridge than at its eave.
    let valley = |[u0, u1]: [f32; 2], v: f32, y: f32, [r0, r1]: [f32; 2]| {
        [[u0, y, v], [u1, y, v], [r1, 47.35, 8.75], [r0, 47.35, 8.75]]
    };
    let across = |[v0, v1]: [f32; 2], u: f32, y: f32, ridge: [f32; 2]| {
        [
            [u, y, v0],
            [u, y, v1],
            [ridge[0], ridge[1], v1],
            [ridge[0], ridge[1], v0],
        ]
    };
    vec![
        // The old house, between its gable walls. The part behind has its ridge the other way, a little higher.
        (along([0.28, 14.67], -0.46, 46.46, [5.35, 49.0]), [false; 2]),
        (along([0.28, 14.67], 11.1, 46.42, [5.35, 49.0]), [false; 2]),
        (
            [
                [-0.45, 46.4, 10.66],
                [-0.45, 46.4, 20.14],
                [7.475, 49.25, 20.14],
                [7.475, 49.25, 5.6],
            ],
            [true, false],
        ),
        (
            [
                [15.4, 46.4, 10.66],
                [15.4, 46.4, 20.14],
                [7.475, 49.25, 20.14],
                [7.475, 49.25, 5.6],
            ],
            [true, false],
        ),
        // The low hipped roof of the porch, which runs into that of the house.
        (
            [
                [4.72, 46.47, -1.98],
                [4.72, 46.47, -0.46],
                [7.475, 47.26, 1.37],
                [7.475, 47.26, -0.1],
            ],
            [false; 2],
        ),
        (
            [
                [10.23, 46.47, -1.98],
                [10.23, 46.47, -0.46],
                [7.475, 47.26, 1.37],
                [7.475, 47.26, -0.1],
            ],
            [false; 2],
        ),
        (
            [
                [4.72, 46.47, -1.98],
                [10.23, 46.47, -1.98],
                [7.485, 47.26, -0.1],
                [7.465, 47.26, -0.1],
            ],
            [false; 2],
        ),
        // The west wing and what joins it to the house.
        (across([3.95, 20.25], -12.35, 45.85, [-8.8, 47.95]), [true; 2]),
        (across([3.95, 20.25], -5.25, 45.85, [-8.8, 47.95]), [true; 2]),
        (along([-15.15, -12.2], 7.6, 45.92, [12.1, 48.95]), [true, false]),
        (along([-15.15, -12.2], 16.85, 45.7, [12.1, 48.95]), [true, false]),
        // Over the main wing they start higher, clear of its rooms.
        (along([-12.2, -8.5], 8.16, 46.3, [12.1, 48.95]), [false, true]),
        (along([-12.2, -8.5], 15.97, 46.3, [12.1, 48.95]), [false, true]),
        (valley([-5.2, 0.0], 5.1, 45.8, [-8.0, 0.0]), [false; 2]),
        (valley([-5.2, 0.0], 12.65, 45.72, [-8.0, 0.0]), [false; 2]),
        // The same in the east, with a small gable at its end.
        (across([3.95, 18.05], 20.35, 45.86, [23.9, 48.05]), [true; 2]),
        (across([3.95, 18.05], 27.45, 45.86, [23.9, 48.05]), [true; 2]),
        (valley([14.95, 20.3], 5.1, 45.8, [14.95, 22.9]), [false; 2]),
        (valley([14.95, 20.3], 12.65, 45.72, [14.95, 22.9]), [false; 2]),
        (along([24.4, 28.25], 7.4, 46.06, [10.15, 47.75]), [false, true]),
        (along([24.4, 28.25], 12.8, 46.12, [10.15, 47.75]), [false, true]),
    ]
}

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([0.0, 0.0, 14.95, 10.6]), 48.6),
        (area([0.0, 10.6, 14.95, 20.4]), 48.8),
        (area([-14.8, 8.0, -8.5, 16.5]), 48.4),
        (area([-12.0, 4.3, -5.6, 19.9]), 47.4),
        (area([-5.6, 5.5, 0.0, 12.3]), 46.9),
        (area([14.95, 5.5, 20.7, 12.3]), 46.9),
        (area([20.7, 4.3, 27.9, 17.7]), 47.5),
        (area([4.75, -1.95, 10.2, 0.0]), 46.9),
    ]
}

const COVER: Cover = Cover {
    inks: [C(0x55585b), C(0x5d6063), C(0x4e5154), C(0x64676a)],
    line: C(0x36393b),
    soffit: C(0xdedacb),
    fascia: TRIM,
};

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(1830);
    for (slope, ends) in slopes() {
        shingles(s, slope.map(|[u, y, v]| SITE.p3(u, y, v)), &COVER, ends, &mut dice);
    }
    let ink = C(0x4b4e51);
    for (r, y) in [
        ([0.3, 5.25, 14.65, 5.45], 49.0),
        ([7.375, 5.6, 7.575, 20.14], 49.25),
        ([-8.9, 3.95, -8.7, 20.25], 47.95),
        ([-15.15, 12.0, -8.5, 12.2], 48.95),
        ([-7.5, 8.65, 0.0, 8.85], 47.35),
        ([23.8, 3.95, 24.0, 18.05], 48.05),
        ([14.95, 8.65, 22.6, 8.85], 47.35),
        ([24.4, 10.05, 28.25, 10.25], 47.75),
    ] {
        cube_on(s, ink, r, [y - 0.07, y + 0.025]);
    }
    // The cross wing in the west ends over the main one.
    poly(
        s,
        STUCCO,
        SITE.right(-8.62),
        &[[8.4, 46.4], [15.9, 46.4], [12.1, 48.8]],
        0.0,
    );
    // A coping along the gable walls of the old house and on the one behind.
    for (u, out) in [(0.15, -1.0f32), (14.8, 1.0)] {
        for (a, b) in [
            ([-0.02, 46.95], [1.2, 46.95]),
            ([1.2, 46.95], [2.55, 47.68]),
            ([3.6, 49.32], [6.96, 49.32]),
            ([8.0, 47.68], [9.43, 46.95]),
            ([9.43, 46.95], [10.65, 46.95]),
        ] {
            beam(
                s,
                TRIM,
                SITE.p3(u, a[1] + 0.03, a[0]),
                SITE.p3(u, b[1] + 0.03, b[0]),
                [0.42, 0.09],
            );
        }
        for v in [2.54, 6.95] {
            chimney(s, [u - 0.22, v, u + 0.22, v + 1.07], [47.2, 50.4]);
        }
        // The half round window of the attic.
        let f = if out < 0.0 { SITE.left(0.0) } else { SITE.right(14.95) };
        let mid = 5.3 * out;
        let fan = |r: f32| {
            (0..=12)
                .map(|i| {
                    let t = std::f32::consts::PI * i as f32 / 12.0;
                    [mid + r * t.cos(), 47.25 + r * t.sin()]
                })
                .collect::<Vec<_>>()
        };
        poly(s, TRIM, f, &fan(0.6), 0.02);
        poly(s, C(0x2c3b44), f, &fan(0.5), 0.036);
        for t in [0.52f32, 1.05, 1.57, 2.09, 2.62] {
            bar(
                s,
                TRIM,
                f,
                [mid, 47.26],
                [mid + 0.52 * t.cos(), 47.25 + 0.52 * t.sin()],
                0.025,
                [0.03, 0.052],
            );
        }
        slab(s, TRIM, f, [mid - 0.7, mid + 0.7], [47.15, 47.25], [0.0, 0.09]);
    }
    for (a, b) in [
        ([-0.02, 46.7], [4.9, 48.36]),
        ([6.05, 49.7], [8.9, 49.7]),
        ([10.05, 48.36], [14.97, 46.7]),
    ] {
        beam(
            s,
            TRIM,
            SITE.p3(a[0], a[1] + 0.03, 20.25),
            SITE.p3(b[0], b[1] + 0.03, 20.25),
            [0.42, 0.09],
        );
    }
    for u in [4.95, 8.88] {
        chimney(s, [u, 20.03, u + 1.12, 20.47], [47.8, 50.9]);
    }
    for u in [-4.95, 20.05] {
        chimney(s, [u - 0.28, 8.4, u + 0.28, 9.1], [46.6, 48.7]);
    }
    cornices(s);
    ceilings(s);
}

fn chimney(s: &mut Scene, r: [f32; 4], [low, high]: [f32; 2]) {
    let wider = |d: f32| [r[0] - d, r[1] - d, r[2] + d, r[3] + d];
    cube_on(s, STUCCO, r, [low, high - 0.25]);
    cube_on(s, TRIM, wider(0.05), [high - 0.36, high - 0.28]);
    cube_on(s, TRIM, wider(0.09), [high - 0.12, high]);
    cube_on(s, STUCCO, wider(0.03), [high - 0.25, high - 0.12]);
    cube_on(s, BLACK, wider(-0.1), [high, high + 0.008]);
}

/// The boards under the eaves of the wings and of the part behind.
fn cornices(s: &mut Scene) {
    let sides: [(Face, [f32; 2], f32); 13] = [
        (SITE.left(0.0), [-20.4, -10.65], 46.26),
        (SITE.right(14.95), [10.65, 20.4], 46.26),
        (SITE.facing(5.5), [-5.6, 0.0], 45.76),
        (SITE.behind(12.3), [0.0, 5.6], 45.72),
        (SITE.left(-12.0), [-8.0, -4.3], 45.76),
        (SITE.left(-12.0), [-19.9, -16.5], 45.76),
        (SITE.right(-5.6), [12.3, 19.9], 45.76),
        (SITE.facing(8.0), [-14.8, -12.0], 45.86),
        (SITE.facing(5.5), [14.95, 20.7], 45.76),
        (SITE.behind(12.3), [-20.7, -14.95], 45.72),
        (SITE.right(27.1), [4.3, 7.8], 45.78),
        (SITE.right(27.1), [12.4, 17.7], 45.78),
        (SITE.left(20.7), [-17.7, -12.3], 45.78),
    ];
    for (f, u, y) in sides {
        slab(s, TRIM, f, u, [y - 0.3, y], [0.0, 0.03]);
        slab(s, TRIM, f, u, [y - 0.09, y], [0.0, 0.11]);
    }
    // The vents in the gables of the wings.
    for (f, c, y) in [
        (SITE.facing(4.3), -8.8, 46.9),
        (SITE.facing(4.3), 23.9, 46.95),
        (SITE.behind(19.9), 8.8, 46.9),
        (SITE.behind(17.7), -23.9, 46.95),
        (SITE.left(-14.8), -12.1, 47.6),
    ] {
        slab(s, TRIM, f, [c - 0.3, c + 0.3], [y - 0.38, y + 0.38], [0.0, 0.03]);
        slab(
            s,
            C(0x25282a),
            f,
            [c - 0.23, c + 0.23],
            [y - 0.31, y + 0.31],
            [0.0, 0.042],
        );
        for i in 0..7 {
            slab(
                s,
                TRIM,
                f,
                [c - 0.23, c + 0.23],
                [y - 0.29 + 0.088 * i as f32, y - 0.25 + 0.088 * i as f32],
                [0.03, 0.06],
            );
        }
    }
}

const PLASTER: Ink = C(0xe4e0d4);

/// The rooms: their inside, their ceiling, and how rich their cornice is.
const ROOMS: [([f32; 4], f32, bool); 21] = [
    ([0.3, 0.3, 5.87, 5.84], CEIL, true),
    ([0.3, 6.02, 5.87, 10.33], CEIL, true),
    ([6.05, 0.3, 9.33, 6.12], CEIL, true),
    ([6.05, 6.3, 9.33, 10.33], CEIL, true),
    ([9.51, 0.3, 14.65, 5.84], CEIL, true),
    ([10.54, 6.02, 14.65, 10.33], CEIL, true),
    ([9.51, 6.02, 10.36, 8.9], CEIL, false),
    ([9.51, 9.08, 10.36, 10.33], CEIL, false),
    ([0.2, 10.63, 6.32, 20.1], CEIL, false),
    ([6.5, 10.63, 14.75, 20.1], CEIL, true),
    ([-5.6, 5.7, 0.0, 12.1], LOW, true),
    ([-11.8, 4.5, -5.78, 9.4], LOW, false),
    ([-9.3, 9.58, -5.78, 13.0], LOW, false),
    ([-14.6, 9.58, -9.48, 13.0], LOW, false),
    ([-14.6, 8.2, -12.18, 9.22], LOW, false),
    ([-14.6, 13.18, -5.8, 16.3], LOW, false),
    ([-11.8, 16.3, -5.8, 19.7], LOW, false),
    ([14.95, 5.7, 20.7, 12.1], LOW, true),
    ([20.88, 4.5, 26.9, 9.4], LOW, false),
    ([20.88, 9.58, 27.7, 13.0], LOW, false),
    ([20.9, 13.18, 26.9, 17.5], LOW, false),
];

fn ceilings(s: &mut Scene) {
    for ([u0, v0, u1, v1], y, rich) in ROOMS {
        SITE.level(
            s,
            PLASTER,
            &[
                [u0 - 0.06, v0 - 0.06],
                [u1 + 0.06, v0 - 0.06],
                [u1 + 0.06, v1 + 0.06],
                [u0 - 0.06, v1 + 0.06],
            ],
            y - 0.004,
            false,
        );
        if !rich {
            continue;
        }
        let deep = if y > 46.0 { 1.0 } else { 0.6 };
        for (f, [a, b]) in [
            (SITE.behind(v0), [-u1, -u0]),
            (SITE.facing(v1), [u0, u1]),
            (SITE.right(u0), [v0, v1]),
            (SITE.left(u1), [-v1, -v0]),
        ] {
            for (low, high, out) in [
                (0.3, 0.24, 0.035),
                (0.24, 0.12, 0.09),
                (0.12, 0.05, 0.17),
                (0.05, 0.004, 0.24),
            ] {
                slab(
                    s,
                    TRIM,
                    f,
                    [a, b],
                    [y - low * deep, y - high * deep],
                    [-0.01, out * deep],
                );
            }
        }
        if y > 46.0 {
            // A rose of plaster round the lamp.
            let q = at((u0 + u1) / 2.0, (v0 + v1) / 2.0).to_array();
            for (r, d) in [(0.62, 0.02), (0.52, 0.035), (0.3, 0.05), (0.16, 0.07)] {
                drum(s, TRIM, q, (y - d, r), (y, r), 28, 0.0);
            }
            let p = at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
            for i in 0..12 {
                let t = i as f32 * std::f32::consts::TAU / 12.0;
                drum(
                    s,
                    TRIM,
                    (p + Vec2::from_angle(t) * 0.42).to_array(),
                    (y - 0.055, 0.045),
                    (y - 0.03, 0.07),
                    8,
                    0.0,
                );
            }
        }
    }
}
