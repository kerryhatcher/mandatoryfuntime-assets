//! The roofs, with the sawn boards and vents of the gables, the chimneys, and the ceilings. Places are `[u, v]`.

use super::super::joseph_league_house::{Cover, shingles};
use super::*;

/// A slope: its eave from one end to the other, and its ridge in the same order, as `[u, y, v]`.
type Slope = [[f32; 3]; 4];

const PEAK: f32 = 42.1;

/// The high roofs, and for each the ends that show their edge.
fn high() -> Vec<(Slope, [bool; 2])> {
    let along = |[u0, u1]: [f32; 2], v: f32, y: f32, ridge: [f32; 2]| {
        [
            [u0, y, v],
            [u1, y, v],
            [u1, ridge[1], ridge[0]],
            [u0, ridge[1], ridge[0]],
        ]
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
        // The northern part, from a gable in front to one behind.
        (along([-4.5, 6.8], 15.5, 39.3, [12.0, PEAK]), [true; 2]),
        (along([-4.5, 1.0], 8.93, 39.64, [12.0, PEAK]), [true, false]),
        (along([1.0, 6.8], 9.22, 39.87, [12.0, PEAK]), [false, true]),
        // The two gables to the side street, with a valley between them.
        (across([1.75, 12.0], 5.2, 39.3, [2.0, PEAK]), [true, false]),
        (across([1.75, 12.0], -0.5, 39.91, [2.0, PEAK]), [true, false]),
        (across([-0.1, 6.75], -6.15, 39.36, [-3.02, PEAK]), [true; 2]),
        (across([-0.1, 6.75], -0.5, 39.91, [-3.02, PEAK]), [true; 2]),
        // Over the front door, and over the porch behind.
        (along([1.5, 7.1], 9.22, 39.87, [8.0, PEAK]), [false, true]),
        (
            [
                [4.72, 38.81, 6.2],
                [7.1, 38.81, 6.2],
                [7.1, PEAK, 8.0],
                [1.5, PEAK, 8.0],
            ],
            [false, true],
        ),
        (along([-4.5, 1.0], 8.93, 39.64, [7.5, 41.2]), [true, false]),
        (along([-4.5, 1.0], 5.9, 39.46, [7.5, 41.2]), [true, false]),
    ]
}

/// The low ones: of the kitchen, the porch behind, the veranda and the bay.
fn low() -> Vec<(Slope, [bool; 2])> {
    vec![
        (
            [
                [-10.15, 37.4, 0.25],
                [-5.7, 37.4, 0.25],
                [-5.7, 38.5, 2.08],
                [-10.15, 38.5, 2.08],
            ],
            [true, false],
        ),
        (
            [
                [-10.15, 37.4, 3.9],
                [-5.7, 37.4, 3.9],
                [-5.7, 38.5, 2.08],
                [-10.15, 38.5, 2.08],
            ],
            [true, false],
        ),
        (
            [
                [-6.15, 37.85, 6.73],
                [-6.15, 37.85, 15.5],
                [-4.1, 38.4, 15.5],
                [-4.1, 38.4, 6.73],
            ],
            [true; 2],
        ),
        (
            [
                [-0.36, 37.76, -0.5],
                [5.72, 37.76, -0.5],
                [4.7, 38.55, 2.1],
                [-0.36, 38.55, 2.1],
            ],
            [true, false],
        ),
        (
            [
                [7.4, 37.76, 1.25],
                [7.4, 37.76, 6.7],
                [4.7, 38.55, 6.7],
                [4.7, 38.55, 2.1],
            ],
            [false; 2],
        ),
        (
            [
                [9.1, 37.76, 5.4],
                [9.1, 37.76, 10.3],
                [6.3, 38.6, 9.7],
                [6.3, 38.6, 6.2],
            ],
            [false; 2],
        ),
    ]
}

/// The corners of the low roofs that have three sides.
const TIPS: [[[f32; 3]; 3]; 6] = [
    [[5.72, 37.76, -0.5], [7.4, 37.76, 1.25], [4.7, 38.55, 2.1]],
    [[6.3, 37.76, 5.4], [9.1, 37.76, 5.4], [6.3, 38.6, 6.2]],
    [[9.1, 37.76, 10.3], [6.3, 37.76, 10.3], [6.3, 38.6, 9.7]],
    [[6.3, 37.95, 10.35], [7.58, 37.95, 11.05], [6.3, 38.6, 11.6]],
    [[7.58, 37.95, 13.05], [6.3, 37.95, 13.75], [6.3, 38.6, 12.5]],
    [[7.58, 37.95, 11.05], [7.58, 37.95, 13.05], [6.3, 38.6, 12.05]],
];

/// The blocks that stand for the roofs from above.
pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (area([-4.1, 9.6, 6.3, 15.1]), 41.4),
        (area([-5.7, 0.35, 4.7, 9.6]), 41.4),
        (area([-9.75, 0.65, -5.7, 3.5]), 38.2),
        (area([4.7, -0.1, 8.65, 10.1]), 38.2),
    ]
}

const COVER: Cover = Cover {
    inks: [C(0x8b7362), C(0x937b69), C(0x826b5b), C(0x9a8271)],
    line: C(0x5f4e42),
    soffit: C(0xd3caab),
    fascia: CREAM,
};

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(1880);
    for (slope, ends) in high().into_iter().chain(low()) {
        shingles(s, slope.map(|[u, y, v]| SITE.p3(u, y, v)), &COVER, ends, &mut dice);
    }
    for (i, tip) in TIPS.iter().enumerate() {
        let c = tip.map(|[u, y, v]| SITE.p3(u, y, v));
        // The bay has a dark cap.
        sheet3(
            s,
            if i > 2 { C(0x3c3a38) } else { C(0x8b7362) },
            &c.map(|p| p + Vec3::Y * 0.012),
            c[0] + Vec3::Y * 500.0,
        );
        sheet3(s, COVER.soffit, &c.map(|p| p - Vec3::Y * 0.1), c[0] - Vec3::Y * 500.0);
        let out = ((c[0] + c[1]) / 2.0 - c[2]).with_y(0.0) * 500.0;
        for way in [out, -out] {
            sheet3(
                s,
                CREAM,
                &[
                    c[0] + Vec3::Y * 0.014,
                    c[1] + Vec3::Y * 0.014,
                    c[1] - Vec3::Y * 0.2,
                    c[0] - Vec3::Y * 0.2,
                ],
                c[0] + way,
            );
        }
    }
    ridges(s);
    // The end of the wing behind, and the white metal where the veranda's roof meets the walls.
    for f in [SITE.behind(6.7), SITE.facing(6.66)] {
        let turn = if f.out.dot(SITE.turned(Vec2::Y)) > 0.0 {
            -1.0
        } else {
            1.0
        };
        poly(
            s,
            SIDING,
            f,
            &[
                [-5.7, 38.66],
                [-0.5, 38.66],
                [-0.5, 39.85],
                [-3.02, 42.0],
                [-5.7, 39.68],
            ]
            .map(|[u, y]| [u * turn, y]),
            0.0,
        );
    }
    for (f, [a, b]) in [
        (SITE.facing(2.1), [-0.33, 4.72]),
        (SITE.right(4.7), [2.1, 6.55]),
        (SITE.facing(6.55), [4.7, 6.3]),
        (SITE.right(6.3), [6.55, 9.7]),
    ] {
        slab(s, WHITE, f, [a, b], [38.4, 38.78], [0.0, 0.03]);
    }
    gables(s);
    for ([u, v], top) in [([0.6, 12.6], 44.0), ([-0.7, 5.3], 43.7)] {
        cube_on(s, BRICK, [u - 0.27, v - 0.38, u + 0.27, v + 0.38], [40.4, top - 0.2]);
        cube_on(
            s,
            C(0x7a3f30),
            [u - 0.33, v - 0.44, u + 0.33, v + 0.44],
            [top - 0.2, top],
        );
        for dv in [-0.18, 0.18] {
            cube_on(
                s,
                BLACK,
                [u - 0.13, v + dv - 0.1, u + 0.13, v + dv + 0.1],
                [top, top + 0.008],
            );
        }
        let mut y = 40.8;
        while y < top - 0.25 {
            cube_on(
                s,
                C(0xa88f80),
                [u - 0.274, v - 0.384, u + 0.274, v + 0.384],
                [y, y + 0.01],
            );
            y += 0.075;
        }
    }
    ceilings(s);
}

fn ridges(s: &mut Scene) {
    let ink = C(0x7d6656);
    for (r, y) in [
        ([-4.5, 11.9, 6.8, 12.1], PEAK),
        ([1.9, 1.75, 2.1, 12.0], PEAK),
        ([-3.12, -0.1, -2.92, 6.75], PEAK),
        ([2.0, 7.92, 7.1, 8.08], PEAK),
        ([-4.5, 7.4, 1.0, 7.6], 41.2),
        ([-10.15, 1.98, -5.7, 2.18], 38.5),
    ] {
        cube_on(s, ink, r, [y - 0.07, y + 0.025]);
    }
}

/// A gable's ornament. `c` is its middle on the face, `half` how far the roof goes to each side, `out` how far it stands out.
struct Gable {
    face: Face,
    c: f32,
    half: [f32; 2],
    peak: f32,
    steep: f32,
    out: f32,
    /// Which sides end in an eave with a return, rather than in a valley.
    ends: [bool; 2],
}

fn gables(s: &mut Scene) {
    let all = [
        Gable {
            face: SITE.facing(0.35),
            c: -3.02,
            half: [3.13, 2.5],
            peak: PEAK,
            steep: 0.875,
            out: 0.43,
            ends: [true, true],
        },
        Gable {
            face: SITE.facing(2.1),
            c: 2.0,
            half: [2.45, 3.2],
            peak: PEAK,
            steep: 0.875,
            out: 0.33,
            ends: [false, true],
        },
        Gable {
            face: SITE.right(6.3),
            c: 12.0,
            half: [2.7, 3.5],
            peak: PEAK,
            steep: 0.8,
            out: 0.48,
            ends: [false, true],
        },
        Gable {
            face: SITE.right(6.3),
            c: 8.0,
            half: [1.8, 1.2],
            peak: PEAK,
            steep: 1.83,
            out: 0.78,
            ends: [true, false],
        },
        Gable {
            face: SITE.left(-4.1),
            c: -12.0,
            half: [3.5, 3.0],
            peak: PEAK,
            steep: 0.8,
            out: 0.38,
            ends: [true, false],
        },
        Gable {
            face: SITE.left(-4.1),
            c: -7.5,
            half: [1.4, 0.7],
            peak: 41.2,
            steep: 1.09,
            out: 0.38,
            ends: [false, false],
        },
    ];
    for g in all {
        let f = g.face;
        for (side, half) in [(-1.0f32, g.half[0]), (1.0, g.half[1])] {
            let line = |t: f32, drop: f32| [g.c + side * half * t, g.peak - g.steep * half * t - drop];
            // A broad board under the edge of the roof, teeth along it, and a second board against the wall.
            for (near, far, d) in [(0.18, 0.42, g.out - 0.03), (0.12, 0.34, 0.016)] {
                let shape = [line(0.0, near), line(1.0, near), line(1.0, far), line(0.0, far)];
                poly(s, CREAM, f, &shape, d);
                poly(
                    s,
                    CREAM,
                    Face::new(f.p(0.0, 0.0, d - 0.03), -f.out),
                    &shape.map(|[u, y]| [-u, y]),
                    0.0,
                );
            }
            let long = half * (1.0 + g.steep * g.steep).sqrt();
            let count = (long / 0.17).round() as usize;
            for i in 0..count {
                let [u, y] = line((i as f32 + 0.5) / count as f32, 0.42);
                slab(
                    s,
                    WHITE,
                    f,
                    [u - 0.045, u + 0.045],
                    [y - 0.09, y + 0.03],
                    [g.out - 0.07, g.out - 0.025],
                );
            }
            let ([u, y], back) = (line(1.0, 0.0), if side < 0.0 { g.ends[0] } else { g.ends[1] });
            if back {
                // The return of the cornice on its brackets.
                let inner = u - side * 0.95;
                let (a, b) = (u.min(inner), u.max(inner));
                slab(s, CREAM, f, [a, b], [y - 0.34, y - 0.2], [0.0, g.out - 0.02]);
                slab(
                    s,
                    WHITE,
                    f,
                    [a - 0.03, b + 0.03],
                    [y - 0.2, y - 0.15],
                    [0.0, g.out + 0.02],
                );
                for i in 0..6 {
                    let u = a + 0.05 + 0.16 * i as f32;
                    slab(
                        s,
                        WHITE,
                        f,
                        [u, u + 0.07],
                        [y - 0.42, y - 0.34],
                        [g.out - 0.09, g.out - 0.03],
                    );
                }
                for t in [0.42, 0.78] {
                    let u = u - side * t;
                    slab(s, CREAM, f, [u - 0.04, u + 0.04], [y - 0.72, y - 0.34], [0.0, 0.12]);
                    slab(s, CREAM, f, [u - 0.035, u + 0.035], [y - 0.5, y - 0.34], [0.12, 0.27]);
                    disc(s, WHITE, f, [u, y - 0.6], 0.05, 0.13);
                }
            }
        }
        // The vent, a square on its corner.
        let (y, big, small) = (g.peak - if g.steep > 1.5 { 1.35 } else { 1.1 }, 0.36, 0.23);
        let turned = |r: f32| [[g.c, y - r * 1.15], [g.c + r, y], [g.c, y + r * 1.15], [g.c - r, y]];
        poly(s, WHITE, f, &turned(big), 0.03);
        poly(s, BLACK, f, &turned(small), 0.044);
        for i in 0..5 {
            let h = -0.16 + 0.08 * i as f32;
            let w = small * (1.0 - h.abs() / (small * 1.15));
            slab(
                s,
                WHITE,
                f,
                [g.c - w, g.c + w],
                [y + h - 0.012, y + h + 0.012],
                [0.03, 0.06],
            );
        }
    }
}

const PLASTER: Ink = C(0xdedacd);

fn ceilings(s: &mut Scene) {
    let level = |s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], y: f32| {
        SITE.level(s, PLASTER, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y, false)
    };
    let rooms = [
        [-3.95, 6.7, 6.15, 9.5],
        [-3.95, 9.62, 0.54, 14.95],
        [0.66, 9.62, 6.15, 14.95],
        [-0.35, 2.25, 4.55, 6.58],
        [-5.55, 0.5, -0.47, 6.58],
    ];
    for r in rooms {
        level(s, [r[0] - 0.08, r[1] - 0.08, r[2] + 0.08, r[3] + 0.08], CEIL - 0.004);
        // The moulding for pictures, a foot under the ceiling.
        let [u0, v0, u1, v1] = r;
        for (f, [a, b]) in [
            (SITE.behind(v0), [-u1, -u0]),
            (SITE.facing(v1), [u0, u1]),
            (SITE.right(u0), [v0, v1]),
            (SITE.left(u1), [-v1, -v0]),
        ] {
            slab(s, WHITE, f, [a, b], [CEIL - 0.34, CEIL - 0.29], [0.0, 0.045]);
        }
    }
    level(s, [-9.62, 0.76, -5.8, 3.4], LOW);
    level(s, [-5.6, 6.8, -4.2, 7.9], LOW + 0.1);
    level(s, [-5.6, 11.7, -4.2, 15.0], LOW + 0.1);
    level(s, [-5.95, 7.95, -4.1, 11.65], LOW + 0.2);
    SITE.level(
        s,
        PLASTER,
        &[[6.2, 10.5], [7.36, 11.15], [7.36, 12.95], [6.2, 13.6]],
        37.8,
        false,
    );
}
