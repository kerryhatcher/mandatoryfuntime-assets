//! The upper parts of the two towers and of the stair turret.

use super::*;
use super::{
    roofs::{crest, eaves, finial},
    walls::{lancet, tall},
};

const COMPASS: [Vec3; 4] = [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X];

pub fn draw(s: &mut Scene) {
    tall_tower(s);
    small_tower(s);
    turret(s);
}

/// A four-sided roof whose slope is cut into steps: each is a height and half its width.
fn square_roof(s: &mut Scene, paint: Ink, at: [f32; 2], steps: &[(f32, f32)]) {
    let steps: Vec<_> = steps
        .iter()
        .map(|&(y, half)| (y, half * std::f32::consts::SQRT_2))
        .collect();
    lathe(s, paint, at, &steps, 4, FRAC_PI_4);
}

/// White ribs up the corners of a square roof.
fn ribs(s: &mut Scene, [x, z]: [f32; 2], (y0, r0): (f32, f32), (y1, r1): (f32, f32), thick: f32) {
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (a, b) = (
            Vec3::new(x + sx * r0, y0, z + sz * r0),
            Vec3::new(x + sx * r1, y1, z + sz * r1),
        );
        let way = (b - a).normalize();
        let out = Vec3::new(sx, 0.0, sz).normalize();
        ink(s, WHITE, |batch| {
            batch.tilted_block(
                (a + b) / 2.0,
                way,
                (out - way * out.dot(way)).normalize(),
                Vec3::new(a.distance(b), thick, thick),
            )
        });
    }
}

fn tall_tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = TALL_TOWER;
    let ([x, z], half) = ([(x0 + x1) / 2.0, (z0 + z1) / 2.0], (x1 - x0) / 2.0);
    for out in COMPASS {
        let f = side(TALL_TOWER, out);
        let street = out == Vec3::NEG_Z || out == Vec3::X;
        if street {
            // A wide window on the first floor, a pair of tall ones, and a pair of pointed ones.
            let hood = |more: f32| -> Vec<[f32; 2]> { arch(0.0, 1.35 + more, 42.7, 0.75 + more, 7) };
            tall(s, f, -0.62, 0.5, [40.75, 42.7]);
            tall(s, f, 0.62, 0.5, [40.75, 42.7]);
            band(s, WHITE, f, &hood(0.0), &hood(0.3), [0.0, 0.14]);
            for u in [-0.72, 0.72] {
                tall(s, f, u, 0.55, [36.8, 38.8]);
                tall(s, f, u, 0.5, [45.5, 48.4]);
                lancet(s, f, u, 0.45, [49.7, 52.2]);
            }
            ring(s, WHITE, f, [0.0, 53.5], 0.42, 0.56, [0.0, 0.1]);
            disc(s, M(Mat::Glass), f, [0.0, 53.5], 0.42, 0.03);
        }
        // The great white arch near the top, which stands on a belt.
        let curve = |r: f32| arch(0.0, r, 52.4, r * 1.25, 9);
        band(s, WHITE, f, &curve(1.95), &curve(2.35), [0.0, 0.16]);
        for way in [-1.0, 1.0] {
            let (a, b) = (way * 1.95, way * (half + 0.1));
            slab(s, WHITE, f, [a.min(b), a.max(b)], [52.1, 52.4], [0.0, 0.16]);
        }
        eaves(s, f, [-half - 0.35, half + 0.35], TOWER_BRICK + 0.55);
        // A white gable stands on each side of the roof, with a wheel where a clock might be.
        let g = f.moved(0.0, 57.35, 0.25);
        slab(s, WHITE, g, [-1.15, 1.15], [0.0, 2.6], [-2.2, 0.0]);
        prism(s, WHITE, g, &[[-1.15, 2.59], [1.15, 2.59], [0.0, 5.5]], [-2.4, 0.0]);
        for way in [-1.0, 1.0] {
            bar(s, WHITE, g, [way * 1.45, 2.0], [0.0, 5.75], 0.28, [-2.4, 0.22]);
            slab(
                s,
                WHITE,
                g,
                [way * 1.2 - 0.18, way * 1.2 + 0.18],
                [0.0, 2.3],
                [0.0, 0.14],
            );
        }
        let shade = C(0xb9b8b0);
        let curve = |r: f32| -> Vec<[f32; 2]> {
            [[-r, 0.35]]
                .into_iter()
                .chain(arch(0.0, r, 2.2, r * 1.5, 7))
                .chain([[r, 0.35]])
                .collect()
        };
        band(s, shade, g, &curve(0.68), &curve(0.78), [0.0, 0.05]);
        ring(s, shade, g, [0.0, 2.15], 0.48, 0.56, [0.0, 0.07]);
        ring(s, shade, g, [0.0, 2.15], 0.2, 0.26, [0.0, 0.07]);
        let tip = g.p(0.0, 5.7, 0.05);
        lathe(
            s,
            WHITE,
            [tip.x, tip.z],
            &[
                (tip.y, 0.13),
                (tip.y + 1.0, 0.09),
                (tip.y + 1.05, 0.17),
                (tip.y + 1.3, 0.03),
            ],
            6,
            0.0,
        );
    }
    cube(
        s,
        WHITE,
        [x0 - 0.45, x1 + 0.45],
        [TOWER_BRICK + 0.55, TOWER_BRICK + 0.9],
        [z0 - 0.45, z1 + 0.45],
    );
    square_roof(s, SLATE, [x, z], &[(57.2, 3.85), (58.3, 3.05), (64.6, 1.5)]);
    ribs(s, [x, z], (58.3, 3.05), (64.6, 1.5), 0.16);
    square_roof(
        s,
        WHITE,
        [x, z],
        &[(64.5, 1.55), (64.75, 1.95), (65.0, 1.95), (65.0, 1.35), (65.35, 1.35)],
    );
    // The open lantern, with a post at each corner and one in the middle of each side.
    for (dx, dz) in [
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
    ] {
        let p = [x + dx * 1.05, z + dz * 1.05];
        lathe(
            s,
            WHITE,
            p,
            &[
                (65.35, 0.2),
                (65.55, 0.2),
                (65.56, 0.12),
                (66.8, 0.12),
                (66.81, 0.22),
                (67.05, 0.22),
            ],
            8,
            0.0,
        );
    }
    square_roof(
        s,
        WHITE,
        [x, z],
        &[(67.0, 1.3), (67.4, 1.3), (67.4, 1.6), (67.75, 1.75), (67.8, 1.75)],
    );
    square_roof(s, SLATE, [x, z], &[(67.8, 1.7), (68.5, 1.15), (74.0, 0.14)]);
    ribs(s, [x, z], (68.5, 1.15), (74.0, 0.12), 0.13);
    lathe(
        s,
        WHITE,
        [x, z],
        &[(73.8, 0.24), (74.1, 0.28), (74.4, 0.12), (74.7, 0.2), (74.95, 0.05)],
        8,
        0.0,
    );
    // The vane.
    let iron = |s: &mut Scene, a: Vec3, size: Vec3| s.mat(Mat::Metal).block(a, Vec3::X, size);
    iron(s, Vec3::new(x, 74.9, z), Vec3::new(0.07, 3.0, 0.07));
    iron(s, Vec3::new(x, 75.7, z), Vec3::new(1.0, 0.05, 0.05));
    iron(s, Vec3::new(x, 75.72, z), Vec3::new(0.05, 0.05, 1.0));
    iron(s, Vec3::new(x + 0.1, 77.4, z), Vec3::new(1.5, 0.07, 0.05));
    iron(s, Vec3::new(x - 0.6, 77.25, z), Vec3::new(0.35, 0.38, 0.04));
}

fn small_tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = SMALL_TOWER;
    let ([x, z], half) = ([(x0 + x1) / 2.0, (z0 + z1) / 2.0], (x1 - x0) / 2.0);
    for out in COMPASS {
        let f = side(SMALL_TOWER, out);
        if out == Vec3::NEG_X || out == Vec3::Z {
            for v in [42.0, 46.0, 50.4] {
                let u = if out == Vec3::Z { -f.right.x * 1.9 } else { 0.0 };
                if out == Vec3::NEG_X || v > 50.0 {
                    lancet(s, f, if v > 50.0 { 0.0 } else { u }, 0.42, [v, v + 2.8]);
                }
            }
        }
        eaves(s, f, [-half - 0.35, half + 0.35], TOWER_BRICK + 0.55);
    }
    cube(
        s,
        WHITE,
        [x0 - 0.45, x1 + 0.45],
        [TOWER_BRICK + 0.55, TOWER_BRICK + 0.85],
        [z0 - 0.45, z1 + 0.45],
    );
    square_roof(s, SLATE, [x, z], &[(57.15, 3.05), (58.1, 2.4), (63.1, 1.25)]);
    ribs(s, [x, z], (58.1, 2.4), (63.1, 1.25), 0.15);
    // The shaft above is eight-sided, in brick between white posts.
    let at = [x, z];
    lathe(
        s,
        WHITE,
        at,
        &[(63.0, 1.35), (63.35, 1.75), (63.7, 1.75), (63.75, 1.2), (64.3, 1.05)],
        8,
        FRAC_PI_8,
    );
    lathe(s, BRICK, at, &[(64.3, 0.82), (67.1, 0.82)], 8, FRAC_PI_8);
    for i in 0..8 {
        let a = FRAC_PI_8 + i as f32 * FRAC_PI_4;
        lathe(
            s,
            WHITE,
            [x + a.cos() * 0.86, z + a.sin() * 0.86],
            &[(64.3, 0.12), (67.1, 0.1)],
            6,
            0.0,
        );
    }
    lathe(
        s,
        WHITE,
        at,
        &[
            (67.0, 0.9),
            (67.3, 1.3),
            (67.55, 1.35),
            (67.6, 0.75),
            (68.1, 0.62),
            (68.4, 1.0),
            (68.6, 1.0),
            (68.65, 0.55),
            (70.6, 0.1),
            (70.7, 0.2),
            (70.95, 0.05),
        ],
        8,
        FRAC_PI_8,
    );
    s.mat(Mat::Metal)
        .block(Vec3::new(x, 70.9, z), Vec3::X, Vec3::new(0.06, 1.4, 0.06));
    finial(s, Vec3::new(x, 71.2, z), 1.2);
}

fn turret(s: &mut Scene) {
    let (at, flat) = TURRET;
    let r = |flat: f32| flat / FRAC_PI_8.cos();
    lathe(
        s,
        WHITE,
        at,
        &[
            (TURRET_BRICK - 0.6, r(flat + 0.08)),
            (TURRET_BRICK - 0.45, r(flat + 0.08)),
        ],
        8,
        FRAC_PI_8,
    );
    for i in 0..8 {
        let a = i as f32 * FRAC_PI_4;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let f = Face::new(Vec3::new(at[0], 0.0, at[1]) + out * flat, out);
        for k in 0..6 {
            let u = (k as f32 - 2.5) * 0.4;
            slab(
                s,
                WHITE,
                f,
                [u - 0.09, u + 0.09],
                [TURRET_BRICK - 0.45, TURRET_BRICK + 0.02],
                [0.0, 0.22],
            );
        }
    }
    lathe(
        s,
        WHITE,
        at,
        &[
            (TURRET_BRICK, r(flat + 0.3)),
            (TURRET_BRICK + 0.25, r(flat + 0.42)),
            (TURRET_BRICK + 0.4, r(flat + 0.42)),
        ],
        8,
        FRAC_PI_8,
    );
    let (low, high) = ((TURRET_BRICK + 0.4, r(flat + 0.3)), (59.5, r(1.45)));
    lathe(
        s,
        SLATE,
        at,
        &[low, (TURRET_BRICK + 1.2, r(flat - 0.2)), high],
        8,
        FRAC_PI_8,
    );
    let corner = |i: usize, (y, r): (f32, f32)| {
        let a = FRAC_PI_8 + i as f32 * FRAC_PI_4;
        Vec3::new(at[0] + r * a.cos(), y, at[1] + r * a.sin())
    };
    for i in 0..8 {
        let (a, b) = (corner(i, (TURRET_BRICK + 1.2, r(flat - 0.2))), corner(i, high));
        let way = (b - a).normalize();
        let out = Vec3::new(a.x - at[0], 0.0, a.z - at[1]).normalize();
        ink(s, WHITE, |batch| {
            batch.tilted_block(
                (a + b) / 2.0,
                way,
                (out - way * out.dot(way)).normalize(),
                Vec3::new(a.distance(b), 0.16, 0.2),
            )
        });
        let top = (59.85, r(1.7));
        crest(s, corner(i, top), corner(i + 1, top), 0.9);
        let p = corner(i, top);
        lathe(
            s,
            WHITE,
            [p.x, p.z],
            &[(59.85, 0.09), (61.0, 0.05), (61.05, 0.13), (61.3, 0.02)],
            6,
            0.0,
        );
    }
    lathe(
        s,
        WHITE,
        at,
        &[(59.45, r(1.5)), (59.6, r(1.75)), (59.85, r(1.75))],
        8,
        FRAC_PI_8,
    );
}
