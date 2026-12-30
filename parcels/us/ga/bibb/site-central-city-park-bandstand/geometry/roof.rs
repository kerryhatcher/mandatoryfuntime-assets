//! The arches between the posts, the eaves, the dome and its spike.

use super::*;

/// Where the arches start, how high they rise, and the top of the beam over them.
pub const SPRING: f32 = -9.15;
const RISE: f32 = 0.75;
const BEAM: f32 = -7.97;
const COLLAR: f32 = 1.75;
const TIN: Ink = C(0x74857f);

pub fn draw(s: &mut Scene) {
    for f in sides(POSTS) {
        arcade(s, f);
    }
    eaves(s);
    dome(s);
    spike(s);
    // The lamp under the ceiling.
    let at: [f32; 2] = MIDDLE.into();
    lathe(s, DARK, at, &[(-8.35, 0.02), (-7.4, 0.02)], 6, 0.0);
    lathe(
        s,
        M(Mat::SignGlow),
        at,
        &[(-8.65, 0.03), (-8.58, 0.12), (-8.47, 0.15), (-8.36, 0.1), (-8.33, 0.03)],
        10,
        0.0,
    );
}

fn arcade(s: &mut Scene, f: Face) {
    let (half, end) = (1.5, POSTS / 2.0);
    let top = |u: f32| {
        if u.abs() < half {
            SPRING + RISE * (1.0 - (u / half).powi(2)).sqrt()
        } else {
            SPRING
        }
    };
    let steps = 24;
    for i in 0..steps {
        let at = |i: usize| -end + 2.0 * end * i as f32 / steps as f32;
        let (a, b) = (at(i), at(i + 1));
        let points = [[a, top(a)], [b, top(b)], [b, BEAM], [a, BEAM]];
        prism(s, CREAM, f, &points, [-0.08, 0.08]);
        // The arch is the same from the stage, and a prism has no back.
        poly(s, CREAM, Face::new(f.at, -f.out), &points, 0.08);
    }
    slab(s, CREAM, f, [-end, end], [BEAM - 0.12, BEAM], [0.08, 0.13]);
    for way in [-1.0, 1.0] {
        // Blue panels in the corners, and a leaf under the crown.
        let mut points = vec![[way * 1.5, -8.2], [way * 0.75, -8.2], [way * 1.5, -8.72]];
        if way > 0.0 {
            points.reverse();
        }
        for (face, d) in [(f, 0.09), (Face::new(f.at, -f.out), 0.09)] {
            poly(s, BLUE, face, &points, d);
        }
        slab(
            s,
            CREAM,
            f,
            [(way * 0.02_f32).min(way * 0.17), (way * 0.02_f32).max(way * 0.17)],
            [-8.55, -8.42],
            [-0.1, 0.1],
        );
    }
    slab(s, CREAM, f, [-0.06, 0.06], [-8.62, -8.36], [-0.11, 0.11]);
    // Small brackets under the eaves.
    for i in 0..4 {
        bracket(
            s,
            f.moved(-1.05 + i as f32 * 0.7, 0.0, 0.08),
            0.045,
            [-8.42, -7.98],
            0.62,
        );
    }
}

/// A curved bracket from a wall out to the eaves.
fn bracket(s: &mut Scene, f: Face, half: f32, [foot, head]: [f32; 2], deep: f32) {
    let across = Face::new(f.at, f.right);
    let way = across.right.dot(f.out);
    let steps = 6;
    for i in 0..steps {
        let at = |i: usize| {
            let a = i as f32 / steps as f32 * TAU / 4.0;
            [way * deep * (1.0 - a.cos()), foot + (head - foot) * a.sin()]
        };
        bar(s, CREAM, across, at(i), at(i + 1), 0.07, [-half, half]);
    }
}

fn eaves(s: &mut Scene) {
    let ring = |r: f32, y: f32| corners(r).map(|p| Vec3::new(p.x, y, p.y)).collect::<Vec<_>>();
    let (edge, top) = (ring(EAVES, EDGE), ring(COLLAR, EDGE + 0.6));
    let (under, inner) = (ring(EAVES - 0.04, EDGE - 0.12), ring(POSTS, BEAM + 0.05));
    let (low, high) = (ring(POSTS - 0.05, BEAM), ring(1.2, BEAM + 0.45));
    let middle = Vec3::new(MIDDLE.x, 0.0, MIDDLE.y);
    let (above, below) = (middle + Vec3::Y * 500.0, middle - Vec3::Y * 500.0);
    for i in 0..6 {
        let j = (i + 1) % 6;
        sheet3(s, TIN, &[edge[i], edge[j], top[j], top[i]], above);
        sheet3(s, SHADE, &[under[i], under[j], inner[j], inner[i]], below);
        sheet3(s, SHADE, &[low[i], low[j], high[j], high[i]], below);
    }
    sheet3(s, SHADE, &high, below);
    for f in sides(EAVES) {
        let half = EAVES / 2.0;
        slab(s, CREAM, f, [-half, half], [EDGE - 0.17, EDGE], [-0.04, 0.0]);
        slab(
            s,
            DARK,
            f,
            [-half - 0.02, half + 0.02],
            [EDGE - 0.03, EDGE + 0.03],
            [-0.05, 0.035],
        );
        // The scalloped edge.
        let count = 32;
        let step = half * 2.0 / count as f32;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * step;
            prism(
                s,
                CREAM,
                f,
                &[
                    [u - step * 0.46, EDGE - 0.17],
                    [u, EDGE - 0.31],
                    [u + step * 0.46, EDGE - 0.17],
                ],
                [-0.035, -0.005],
            );
        }
    }
    // A longer bracket at each corner.
    for i in 0..6 {
        let out = Vec2::from_angle(i as f32 * FRAC_PI_3);
        let at = MIDDLE + out * (POSTS + 0.17);
        bracket(
            s,
            Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(out.x, 0.0, out.y)),
            0.06,
            [SPRING, BEAM],
            1.1,
        );
    }
}

fn dome(s: &mut Scene) {
    let at: [f32; 2] = MIDDLE.into();
    let sides = 32;
    lathe(s, BLUE, at, &[(EDGE + 0.4, 1.55), (-6.3, 1.5)], sides, 0.0);
    lathe(
        s,
        CREAM,
        at,
        &[
            (-6.42, 1.5),
            (-6.4, 1.86),
            (-6.26, 1.9),
            (-6.2, 1.84),
            (-6.1, 1.5),
            (-6.08, 1.42),
        ],
        sides,
        0.0,
    );
    let round: Vec<(f32, f32)> = (0..=9)
        .map(|i| i as f32 / 9.0 * TAU / 4.0)
        .map(|a| (-6.1 + 1.56 * a.sin(), 0.12 + 1.27 * a.cos()))
        .collect();
    lathe(s, TIN, at, &round, sides, 0.0);
    // Scallops that hang from the collar, and a crest that stands on it.
    for i in 0..44 {
        let a = i as f32 / 44.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let f = Face::new(Vec3::new(at[0], 0.0, at[1]) + out * 1.84, out);
        prism(s, CREAM, f, &[[-0.12, -6.4], [0.0, -6.55], [0.12, -6.4]], [-0.02, 0.01]);
        let f = f.moved(0.0, 0.0, -0.3);
        prism(
            s,
            CREAM,
            f,
            &[
                [-0.085, -6.12],
                [0.085, -6.12],
                [0.04, -6.0],
                [0.075, -5.92],
                [0.0, -5.8],
                [-0.075, -5.92],
                [-0.04, -6.0],
            ],
            [-0.012, 0.012],
        );
    }
}

fn spike(s: &mut Scene) {
    let at: [f32; 2] = MIDDLE.into();
    lathe(
        s,
        DARK,
        at,
        &[
            (-4.62, 0.36),
            (-4.5, 0.32),
            (-4.42, 0.15),
            (-4.3, 0.15),
            (-4.2, 0.27),
            (-4.05, 0.3),
            (-3.93, 0.24),
            (-3.88, 0.12),
            (-3.72, 0.1),
            (-3.68, 0.2),
            (-3.6, 0.2),
            (-3.56, 0.05),
        ],
        14,
        0.0,
    );
    // Four curved arms make the shape of a lyre, and meet at the tip.
    for out in [Vec3::X, Vec3::Z] {
        let f = Face::new(Vec3::new(at[0], 0.0, at[1]), out);
        for way in [-1.0, 1.0] {
            let line = [
                [0.06, -3.58],
                [0.24, -3.45],
                [0.29, -3.3],
                [0.2, -3.15],
                [0.17, -3.0],
                [0.02, -2.15],
            ]
            .map(|[u, v]: [f32; 2]| [way * u, v]);
            for pair in line.windows(2) {
                bar(s, DARK, f, pair[0], pair[1], 0.05, [-0.025, 0.025]);
            }
            for u in [0.05, 0.12] {
                slab(
                    s,
                    DARK,
                    f,
                    [way * u - 0.008, way * u + 0.008],
                    [-3.55, -3.05],
                    [-0.008, 0.008],
                );
            }
        }
        slab(s, DARK, f, [-0.2, 0.2], [-3.08, -3.04], [-0.02, 0.02]);
    }
    lathe(s, DARK, at, &[(-2.25, 0.03), (-2.0, 0.005)], 6, 0.0);
}
