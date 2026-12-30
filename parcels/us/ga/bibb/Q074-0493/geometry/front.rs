//! The front towards High Place: the gable, the doors and the two towers.

use super::*;

/// The face of a wall that looks along `+x`, with its middle at `z`. Heights on it are heights in the game.
fn east(x: f32, z: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, z), Vec3::X)
}

pub fn draw(s: &mut Scene) {
    gable(s);
    narthex(s);
    tall_tower(s);
    small_tower(s);
}

/// A band of pattern in the brick: small stepped squares between two stone lines.
pub fn pattern(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], d: f32) {
    slab(s, PATTERN, f, [a, b], [low, high], [d, d + 0.03]);
    let count = ((b - a) / 0.42).round().max(1.0) as usize;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * (b - a) / count as f32;
        let v = (low + high) / 2.0;
        let r = (high - low) * 0.38;
        poly(
            s,
            STONE,
            f,
            &[[u - 0.16, v], [u, v - r], [u + 0.16, v], [u, v + r]],
            d + 0.035,
        );
    }
}

pub fn belt(s: &mut Scene, f: Face, span: [f32; 2], v: f32, tall: f32, d: f32) {
    slab(s, STONE, f, span, [v, v + tall], [0.0, d]);
}

/// The west gable wall with its great window.
fn gable(s: &mut Scene) {
    let [_, z0, x, z1] = NAVE;
    let middle = (z0 + z1) / 2.0;
    let half = (z1 - z0) / 2.0;
    let f = east(x + 0.02, middle);
    let slope = |v: f32| half * (RIDGE - v) / (RIDGE - EAVES);
    poly(
        s,
        BRICK,
        f,
        &[[-half, 23.0], [half, 23.0], [half, EAVES], [0.0, RIDGE], [-half, EAVES]],
        0.0,
    );
    for v in [35.6, 37.4, 39.4, 41.2] {
        let half = slope(v + 0.2) - 0.2;
        belt(s, f, [-half, half], v, 0.2, 0.05);
    }
    let half_way = slope(39.0) - 0.4;
    for side in [[-half_way, -3.0], [3.0, half_way]] {
        pattern(s, f, side, [38.5, 39.2], 0.0);
    }
    // The point of the gable is all pattern.
    let top = 42.7;
    poly(
        s,
        PATTERN,
        f,
        &[[-slope(top), top], [slope(top), top], [0.0, RIDGE]],
        0.03,
    );
    let mut v = top + 0.25;
    while v < RIDGE - 0.6 {
        let half = slope(v) - 0.2;
        let count = (half * 2.0 / 0.45) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            poly(
                s,
                STONE,
                f,
                &[[u - 0.13, v], [u, v - 0.13], [u + 0.13, v], [u, v + 0.13]],
                0.04,
            );
        }
        v += 0.42;
    }
    // White boards up both slopes.
    for side in [-1.0f32, 1.0] {
        let end = [side * (half + 0.25), EAVES - 0.25];
        bar(s, WHITE, f, end, [0.0, RIDGE + 0.12], 0.42, [0.0, 0.45]);
        for i in 0..22 {
            let t = (i as f32 + 0.5) / 22.0;
            let (u, v) = (end[0] * (1.0 - t), end[1] + (RIDGE - 0.35 - end[1]) * t);
            slab(s, WHITE, f, [u - 0.09, u + 0.09], [v - 0.28, v - 0.02], [0.0, 0.2]);
        }
    }
    lathe(
        s,
        WHITE,
        [x + 0.2, middle],
        &[
            (RIDGE + 0.1, 0.1),
            (RIDGE + 0.6, 0.06),
            (RIDGE + 0.7, 0.16),
            (RIDGE + 0.95, 0.02),
        ],
        8,
        0.0,
    );
    // A small three-sided window high up.
    let small = arch(0.0, 0.42, 41.75, 0.75, 6);
    prism(
        s,
        STONE,
        f,
        &{
            let mut p = arch(0.0, 0.62, 41.6, 1.05, 6);
            p.extend([[0.62, 41.45], [-0.62, 41.45]]);
            p
        },
        [0.0, 0.08],
    );
    poly(s, PANE, f, &small, 0.09);

    // The great window: a round head full of tracery, over seven lancets.
    let (spring, r, foot) = (37.0, 2.65, 33.9);
    let head = circle(0.0, spring, r, 0.0, std::f32::consts::PI, 24);
    let rim = circle(0.0, spring, r + 0.4, 0.0, std::f32::consts::PI, 24);
    band(s, BRICK, f, &head, &rim, [0.0, 0.1]);
    for i in 0..=8 {
        let a = i as f32 * std::f32::consts::PI / 8.0;
        let (sin, cos) = a.sin_cos();
        bar(
            s,
            STONE,
            f,
            [cos * r, spring + sin * r],
            [cos * (r + 0.45), spring + sin * (r + 0.45)],
            0.4,
            [0.0, 0.13],
        );
    }
    poly(s, C(0x7f97a3), f, &head, 0.03);
    slab(s, STONE, f, [-r - 0.35, r + 0.35], [spring - 0.28, spring], [0.0, 0.14]);
    let circles = [
        (0.0, 38.55, 0.72),
        (-1.36, 38.0, 0.62),
        (1.36, 38.0, 0.62),
        (-0.68, 37.5, 0.42),
        (0.68, 37.5, 0.42),
        (-2.1, 37.4, 0.35),
        (2.1, 37.4, 0.35),
        (-0.95, 39.05, 0.4),
        (0.95, 39.05, 0.4),
    ];
    for (u, v, r) in circles {
        ring(s, WHITE, f, [u, v], r - 0.09, r, [0.03, 0.1]);
        for k in 0..4 {
            let (sin, cos) = (k as f32 * std::f32::consts::FRAC_PI_2 + std::f32::consts::FRAC_PI_4).sin_cos();
            disc(
                s,
                C(0x3c5a73),
                f,
                [u + cos * r * 0.4, v + sin * r * 0.4],
                r * 0.33,
                0.045,
            );
        }
    }
    for i in 0..7 {
        let u = -2.28 + i as f32 * 0.76;
        let mut lancet = arch(u, 0.25, 36.15, 0.4, 5);
        lancet.extend([[u + 0.25, foot], [u - 0.25, foot]]);
        poly(s, C(0x4c6b80), f, &lancet, 0.05);
        for side in [-0.33, 0.33] {
            slab(
                s,
                STONE,
                f,
                [u + side - 0.05, u + side + 0.05],
                [foot, 36.6],
                [0.0, 0.12],
            );
        }
    }
    slab(s, STONE, f, [-2.9, 2.9], [foot - 0.25, foot], [0.0, 0.2]);
}

/// The low entrance hall, its slate roof, and the steep white gable over the middle door.
fn narthex(s: &mut Scene) {
    let [x0, z0, x1, z1] = NARTHEX;
    let (middle, half) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
    cube(s, BRICK, [x0, x1], [23.0, 31.2], [z0, z1]);
    let up = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    sheet3(
        s,
        SHINGLE,
        &[
            up(x0, 33.3, z0),
            up(x0, 33.3, z1),
            up(x1 + 0.25, 31.2, z1),
            up(x1 + 0.25, 31.2, z0),
        ],
        up(x1, 60.0, middle),
    );
    let f = east(x1, middle);
    slab(s, WHITE, f, [-half, half], [31.0, 31.25], [0.0, 0.28]);
    belt(s, f, [-half, half], 30.4, 0.22, 0.05);
    belt(s, f, [-half, half], 27.4, 0.22, 0.07);
    belt(s, f, [-half, half], 25.2, 0.3, 0.12);
    for u in [-3.6, 3.6] {
        slab(s, STONE, f, [u - 0.95, u + 0.95], [27.9, 29.75], [0.0, 0.08]);
        for du in [-0.55, 0.0, 0.55] {
            panel(s, PANE, f, [u + du - 0.21, u + du + 0.21], [28.1, 29.5], 0.09);
        }
    }
    let f = east(x1 + 0.1, DOOR);
    slab(s, BRICK, f, [-1.9, 1.9], [23.0, 31.0], [0.0, 0.5]);
    let f = f.moved(0.0, 0.0, 0.5);
    let (foot, top, wide) = (30.6, 35.0, 2.35);
    prism(s, BRICK, f, &[[-1.9, 31.0], [1.9, 31.0], [0.0, top - 0.5]], [-1.2, 0.0]);
    for side in [-1.0f32, 1.0] {
        bar(s, WHITE, f, [side * wide, foot], [0.0, top], 0.34, [-1.3, 0.25]);
        slab(
            s,
            WHITE,
            f,
            [side * wide - 0.2, side * wide + 0.2],
            [foot - 0.35, foot + 0.1],
            [-0.3, 0.3],
        );
        slab(
            s,
            STONE,
            f,
            if side > 0.0 { [1.45, 1.9] } else { [-1.9, -1.45] },
            [29.2, 29.6],
            [0.0, 0.1],
        );
    }
    lathe(
        s,
        WHITE,
        [x1 + 0.6, DOOR],
        &[(top, 0.08), (top + 0.35, 0.16), (top + 0.7, 0.02)],
        8,
        0.0,
    );
    portal(s, f, 0.0);
}

/// A pointed doorway in a stone surround: two dark leaves with long panes under a glazed head.
fn portal(s: &mut Scene, f: Face, u: f32) {
    let (half, spring, rise) = (1.12, 30.1, 2.0);
    let (inner, outer) = (
        arch(u, half, spring, rise, 12),
        arch(u, half + 0.42, spring, rise + 0.55, 12),
    );
    band(s, STONE, f, &inner, &outer, [0.0, 0.12]);
    for side in [-1.0f32, 1.0] {
        let (a, b) = (u + side * half, u + side * (half + 0.42));
        slab(s, STONE, f, [a.min(b), a.max(b)], [spring - 0.5, spring], [0.0, 0.12]);
        slab(s, STONE, f, [a.min(b), a.max(b)], [28.2, 28.7], [0.0, 0.12]);
        slab(
            s,
            WHITE,
            f,
            [a.min(a - side * 0.12), a.max(a - side * 0.12)],
            [FLOOR, spring],
            [0.0, 0.1],
        );
    }
    poly(s, WHITE, f, &inner, 0.03);
    let glass = arch(u, half - 0.16, spring + 0.12, rise - 0.3, 12);
    poly(s, M(Mat::LitWindow), f, &glass, 0.05);
    for du in [-0.36, 0.36] {
        slab(
            s,
            WHITE,
            f,
            [u + du - 0.03, u + du + 0.03],
            [spring, spring + 1.1],
            [0.03, 0.09],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [u - half, u + half],
        [spring - 0.12, spring + 0.12],
        [0.0, 0.12],
    );
    slab(
        s,
        C(0x23282b),
        f,
        [u - half + 0.1, u + half - 0.1],
        [FLOOR, spring - 0.1],
        [0.0, 0.05],
    );
    for k in 0..4 {
        let at = u - 0.75 + k as f32 * 0.5;
        slab(
            s,
            C(0x596a70),
            f,
            [at - 0.13, at + 0.13],
            [FLOOR + 0.5, spring - 0.45],
            [0.05, 0.06],
        );
    }
    slab(
        s,
        C(0x0d0f10),
        f,
        [u - 0.015, u + 0.015],
        [FLOOR, spring - 0.12],
        [0.05, 0.06],
    );
    for side in [-0.08, 0.08] {
        slab(
            s,
            M(Mat::Gold),
            f,
            [u + side - 0.02, u + side + 0.02],
            [FLOOR + 1.0, FLOOR + 1.3],
            [0.05, 0.11],
        );
    }
}

/// Buttresses at the corners of a tower, on the face it is called for: each is a run of brick that gets thinner at
/// stone slopes.
fn buttresses(s: &mut Scene, f: Face, half: f32, wide: f32, steps: &[(f32, f32)], foot: f32) {
    for side in [-1.0f32, 1.0] {
        let span = if side > 0.0 {
            [half - wide, half]
        } else {
            [-half, wide - half]
        };
        let mut low = foot;
        for &(top, d) in steps {
            slab(s, BRICK, f, span, [low, top], [0.0, d]);
            let (a, b) = (span[0] - 0.04, span[1] + 0.04);
            sheet3(
                s,
                STONE,
                &[
                    f.p(a, top, d + 0.06),
                    f.p(b, top, d + 0.06),
                    f.p(b, top + 0.75, 0.0),
                    f.p(a, top + 0.75, 0.0),
                ],
                f.p(0.0, top + 9.0, 9.0),
            );
            slab(s, STONE, f, [a, b], [top - 0.22, top], [0.0, d + 0.07]);
            for u in [a, b] {
                sheet3(
                    s,
                    STONE,
                    &[f.p(u, top, d + 0.06), f.p(u, top + 0.75, 0.0), f.p(u, top, 0.0)],
                    f.p(u + (u - span[0] - wide / 2.0) * 9.0, top, 0.0),
                );
            }
            low = top;
        }
    }
}

/// The four faces of a tower, first the one to the street, with half the width of each.
fn faces([x0, z0, x1, z1]: [f32; 4]) -> [(Face, f32); 4] {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let (a, b) = ((x1 - x0) / 2.0, (z1 - z0) / 2.0);
    [
        (east(x1, z), b),
        (Face::new(Vec3::new(x, 0.0, z0), -Vec3::Z), a),
        (Face::new(Vec3::new(x0, 0.0, z), -Vec3::X), b),
        (Face::new(Vec3::new(x, 0.0, z1), Vec3::Z), a),
    ]
}

fn tall_tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = TALL;
    let [eaves, ridge] = TALL_ROOF;
    cube(s, BRICK, [x0, x1], [21.0, eaves], [z0, z1]);
    for (i, (f, half)) in faces(TALL).into_iter().enumerate() {
        let all = [-half - 0.03, half + 0.03];
        for v in [33.4, 38.9, 42.0, 46.7, 49.2, 51.6] {
            belt(s, f, all, v, 0.24, 0.07);
        }
        belt(s, f, all, 27.4, 0.26, 0.1);
        pattern(s, f, all, [41.2, 41.95], 0.0);
        pattern(s, f, all, [48.4, 49.15], 0.0);
        // Only the two faces to the streets go down past the church's roof.
        if i < 2 {
            buttresses(
                s,
                f,
                half + 0.05,
                1.05,
                &[(33.6, 0.75), (41.0, 0.45), (46.4, 0.2)],
                21.5,
            );
            for u in [-0.95, 0.0, 0.95] {
                slab(s, STONE, f, [u - 0.3, u + 0.3], [34.5, 34.7], [0.0, 0.1]);
                slab(s, STONE, f, [u - 0.3, u + 0.3], [38.55, 38.85], [0.0, 0.06]);
                panel(s, PANE, f, [u - 0.17, u + 0.17], [34.7, 38.55], 0.05);
            }
        }
        for u in [-0.68, 0.68] {
            slab(s, STONE, f, [u - 0.62, u + 0.62], [46.35, 46.7], [0.0, 0.08]);
            slab(s, STONE, f, [u - 0.6, u + 0.6], [42.5, 42.75], [0.0, 0.14]);
            slab(s, C(0x5d6a70), f, [u - 0.5, u + 0.5], [42.75, 46.35], [0.0, 0.04]);
            panel(s, PANE, f, [u - 0.43, u + 0.43], [42.8, 45.4], 0.05);
            for k in 1..4 {
                let v = 42.75 + k as f32 * 0.88;
                slab(
                    s,
                    C(0x5d6a70),
                    f,
                    [u - 0.5, u + 0.5],
                    [v - 0.03, v + 0.03],
                    [0.04, 0.07],
                );
            }
        }
        if i % 2 == 0 {
            belfry(s, f, half);
        } else {
            // Two plain openings under the eaves.
            for u in [-0.8, 0.8] {
                slab(s, STONE, f, [u - 0.6, u + 0.6], [49.9, 50.1], [0.0, 0.12]);
                slab(s, C(0x1d1c1b), f, [u - 0.45, u + 0.45], [50.1, 52.0], [0.0, 0.03]);
                for k in 0..6 {
                    let v = 50.2 + k as f32 * 0.31;
                    slab(s, STONE, f, [u - 0.45, u + 0.45], [v, v + 0.09], [0.03, 0.09]);
                }
            }
            slab(
                s,
                WHITE,
                f,
                [-half - 0.2, half + 0.2],
                [eaves - 0.45, eaves],
                [0.0, 0.3],
            );
        }
    }
    portal(s, east(x1 + 0.1, NORTH_DOOR), 0.0);
    // A tall window beside the way in, on Washington Avenue.
    let north = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), -Vec3::Z);
    sash(s, north, 0.0, 28.6, 1.15, 3.2);
    sash(s, north, 0.0, 23.9, 1.1, 1.5);
    // The roof, between two gables with white copings.
    let (zm, up) = ((z0 + z1) / 2.0, |x: f32, y: f32, z: f32| Vec3::new(x, y, z));
    for z in [z0, z1] {
        sheet3(
            s,
            COPPER,
            &[up(x0, eaves, z), up(x1, eaves, z), up(x1, ridge, zm), up(x0, ridge, zm)],
            up((x0 + x1) / 2.0, 90.0, zm + (z - zm) * 9.0),
        );
    }
    // The turret at the back corner, with a slate cone.
    let at = [-429.3, 320.6];
    lathe(s, BRICK, at, &[(21.5, 1.5), (35.6, 1.5)], 8, 0.39);
    for v in [27.4, 33.2] {
        lathe(s, STONE, at, &[(v, 1.56), (v + 0.25, 1.56)], 8, 0.39);
    }
    lathe(s, WHITE, at, &[(35.2, 1.6), (35.5, 1.75), (35.8, 1.85)], 8, 0.39);
    lathe(s, SLATE, at, &[(35.8, 1.85), (37.0, 1.25), (40.4, 0.05)], 8, 0.39);
    let f = Face::new(Vec3::new(at[0], 0.0, at[1] - 1.39), -Vec3::Z);
    slab(s, STONE, f, [-0.32, 0.32], [31.0, 33.1], [0.0, 0.05]);
    panel(s, PANE, f, [-0.2, 0.2], [31.15, 32.9], 0.06);
}

/// The great louvred opening at the top of the tall tower and the steep gable over it.
fn belfry(s: &mut Scene, f: Face, half: f32) {
    let [eaves, ridge] = TALL_ROOF;
    poly(s, BRICK, f, &[[-half, eaves], [half, eaves], [0.0, ridge]], 0.01);
    let (w, foot, spring) = (1.25, 50.0, 52.8);
    let (inner, outer) = (arch(0.0, w, spring, 1.75, 14), arch(0.0, w + 0.32, spring, 2.15, 14));
    band(s, STONE, f, &inner, &outer, [0.0, 0.14]);
    let mut hole = inner;
    hole.extend([[w, foot], [-w, foot]]);
    poly(s, WHITE, f, &hole, 0.03);
    // Two louvred lights under a wheel of eight holes.
    for u in [-0.58, 0.58] {
        slab(
            s,
            C(0x1d1c1b),
            f,
            [u - 0.46, u + 0.46],
            [foot + 0.1, spring - 0.1],
            [0.03, 0.04],
        );
        for k in 0..6 {
            let v = foot + 0.2 + k as f32 * 0.43;
            slab(s, WHITE, f, [u - 0.46, u + 0.46], [v, v + 0.16], [0.04, 0.1]);
        }
    }
    for k in 0..8 {
        let (sin, cos) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        disc(s, C(0x1d1c1b), f, [cos * 0.4, 53.45 + sin * 0.4], 0.12, 0.05);
    }
    disc(s, C(0x1d1c1b), f, [0.0, 53.45], 0.13, 0.05);
    slab(s, STONE, f, [-w - 0.3, w + 0.3], [foot - 0.25, foot], [0.0, 0.2]);
    poly(
        s,
        C(0x1d1c1b),
        f,
        &[[-0.35, 57.0], [0.0, 56.6], [0.35, 57.0], [0.0, 57.4]],
        0.05,
    );
    for side in [-1.0f32, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [side * (half + 0.2), eaves - 0.3],
            [0.0, ridge + 0.15],
            0.5,
            [-0.35, 0.35],
        );
        // Stone knobs at the feet of the gable.
        slab(
            s,
            WHITE,
            f,
            [side * half - 0.35, side * half + 0.35],
            [eaves - 0.9, eaves + 0.6],
            [-0.3, 0.42],
        );
        slab(
            s,
            WHITE,
            f,
            [side * half - 0.22, side * half + 0.22],
            [eaves + 0.6, eaves + 1.0],
            [-0.2, 0.3],
        );
    }
    slab(s, WHITE, f, [-0.3, 0.3], [ridge - 0.1, ridge + 0.6], [-0.3, 0.4]);
}

fn small_tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = SMALL;
    let [eaves, top] = SMALL_ROOF;
    let at = [(x0 + x1) / 2.0, (z0 + z1) / 2.0];
    cube(s, BRICK, [x0, x1], [23.0, eaves], [z0, z1]);
    for (i, (f, half)) in faces(SMALL).into_iter().enumerate() {
        let all = [-half - 0.03, half + 0.03];
        for v in [33.0, 36.2, 42.6] {
            belt(s, f, all, v, 0.22, 0.06);
        }
        pattern(s, f, all, [36.8, 37.5], 0.0);
        // A white lattice under the eaves.
        slab(s, WHITE, f, [-half - 0.12, half + 0.12], [43.7, eaves], [0.0, 0.16]);
        for k in 0..12 {
            let u = -half + (k as f32 + 0.5) * half / 6.0;
            poly(
                s,
                PATTERN,
                f,
                &[[u - 0.13, 44.4], [u, 44.15], [u + 0.13, 44.4], [u, 44.65]],
                0.17,
            );
        }
        slab(
            s,
            WHITE,
            f,
            [-half - 0.3, half + 0.3],
            [eaves - 0.15, eaves + 0.05],
            [0.0, 0.35],
        );
        // The arched opening with slats, and a small gable on the roof above it.
        let mut hole = arch(0.0, 0.72, 40.6, 1.1, 10);
        let rim = arch(0.0, 0.98, 40.6, 1.45, 10);
        band(s, STONE, f, &hole, &rim, [0.0, 0.1]);
        hole.extend([[0.72, 38.3], [-0.72, 38.3]]);
        poly(s, WHITE, f, &hole, 0.03);
        for k in 0..9 {
            let v = 38.45 + k as f32 * 0.24;
            slab(s, C(0x55534e), f, [-0.62, 0.62], [v, v + 0.06], [0.03, 0.05]);
        }
        slab(s, STONE, f, [-1.0, 1.0], [38.1, 38.3], [0.0, 0.15]);
        if i == 0 || i == 3 {
            for u in [-0.42, 0.42] {
                slab(s, STONE, f, [u - 0.36, u + 0.36], [35.75, 36.0], [0.0, 0.07]);
                panel(s, PANE, f, [u - 0.24, u + 0.24], [33.6, 35.75], 0.04);
            }
            slab(s, STONE, f, [-0.85, 0.85], [33.4, 33.6], [0.0, 0.12]);
        }
        if i == 0 {
            buttresses(s, f, half + 0.05, 0.8, &[(33.0, 0.65), (36.4, 0.35)], 23.5);
            portal(s, f.moved(0.0, 0.0, 0.1), SMALL_DOOR);
            belt(s, f, all, 25.2, 0.3, 0.12);
        }
        let roof = f.moved(0.0, 0.0, -0.55);
        prism(s, COPPER, roof, &[[-0.5, 46.6], [0.5, 46.6], [0.0, 47.7]], [-0.6, 0.1]);
        poly(s, WHITE, roof, &[[-0.32, 46.75], [0.32, 46.75], [0.0, 47.4]], 0.12);
    }
    // The roof: a steep skirt, then a pyramid, with a tall finial and a cross-shaped vane.
    let reach = (x1 - x0) / 2.0 * std::f32::consts::SQRT_2;
    lathe(
        s,
        COPPER,
        at,
        &[(eaves, reach + 0.3), (46.6, reach * 0.78), (top, 0.12)],
        4,
        std::f32::consts::FRAC_PI_4,
    );
    lathe(
        s,
        WHITE,
        at,
        &[
            (top - 0.1, 0.14),
            (top + 0.3, 0.26),
            (top + 0.6, 0.1),
            (top + 1.3, 0.05),
            (top + 1.35, 0.14),
            (top + 1.5, 0.03),
            (top + 2.3, 0.02),
        ],
        8,
        0.0,
    );
    cube(
        s,
        IRON,
        [at[0] - 0.02, at[0] + 0.02],
        [top + 1.95, top + 2.0],
        [at[1] - 0.3, at[1] + 0.3],
    );
}

/// Where the small tower's door is from the middle of its face.
const SMALL_DOOR: f32 = 0.0;
