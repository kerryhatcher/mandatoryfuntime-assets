// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! What was made to be looked at: the painted bear, the pink bench that waves, the bee in the tree, the park's sign on its
//! red wall, and the triangles painted in the avenue.

use std::f32::consts::TAU;

use super::*;
use crate::outdoors::rect;

const BEAR: Vec2 = vec2(-827.7, 427.8);
/// The ends of the pink bench.
const WAVE: [Vec2; 2] = [vec2(-837.7, 412.8), vec2(-836.1, 414.05)];
const BEE: Vec2 = vec2(-838.7, 408.0);
/// The outer edge of each painted part of the avenue.
const ISLANDS: [&[[f32; 2]]; 2] = [
    &[
        [-798.6, 426.5],
        [-790.0, 425.95],
        [-780.0, 425.3],
        [-771.1, 424.9],
        [-772.0, 426.0],
        [-773.3, 427.4],
        [-775.0, 428.0],
        [-777.5, 428.45],
        [-780.0, 428.75],
        [-785.0, 429.0],
        [-789.4, 428.95],
        [-793.4, 428.3],
        [-798.6, 426.95],
    ],
    &[
        [-764.7, 424.35],
        [-758.6, 424.05],
        [-759.4, 425.1],
        [-761.5, 426.35],
        [-762.9, 426.25],
        [-764.0, 425.2],
    ],
];
/// The shapes in them. The white under them shows as lines between.
const SHAPES: [(Mat, &[[f32; 2]]); 19] = [
    (
        Mat::Rose,
        &[
            [-798.5, 426.6],
            [-792.0, 426.15],
            [-793.7, 427.95],
            [-798.0, 427.0],
        ],
    ),
    (
        Mat::BlueCloth,
        &[
            [-793.7, 427.95],
            [-791.8, 426.6],
            [-790.6, 427.7],
            [-791.4, 428.5],
        ],
    ),
    (
        Mat::Sage,
        &[[-792.0, 426.1], [-790.0, 426.0], [-791.1, 427.0]],
    ),
    (
        Mat::Rose,
        &[
            [-791.1, 427.1],
            [-789.7, 426.0],
            [-783.6, 426.8],
            [-789.0, 428.75],
        ],
    ),
    (
        Mat::Rose,
        &[[-791.3, 428.5], [-790.5, 427.75], [-789.5, 428.85]],
    ),
    (
        Mat::BlueCloth,
        &[[-789.5, 425.95], [-780.3, 425.35], [-783.5, 426.7]],
    ),
    (
        Mat::BlueCloth,
        &[
            [-788.8, 428.9],
            [-783.5, 426.9],
            [-780.3, 427.4],
            [-784.4, 428.95],
        ],
    ),
    (
        Mat::Sage,
        &[[-784.2, 428.95], [-780.3, 427.45], [-780.1, 428.7]],
    ),
    (
        Mat::Rose,
        &[
            [-783.3, 426.8],
            [-779.7, 425.35],
            [-778.4, 426.8],
            [-780.2, 427.25],
        ],
    ),
    (
        Mat::BlueCloth,
        &[
            [-780.2, 427.35],
            [-778.3, 426.9],
            [-777.5, 428.35],
            [-780.0, 428.65],
        ],
    ),
    (
        Mat::BlueCloth,
        &[
            [-779.4, 425.4],
            [-776.9, 425.2],
            [-776.5, 426.1],
            [-778.4, 426.7],
        ],
    ),
    (
        Mat::Rose,
        &[[-776.8, 425.2], [-773.9, 425.1], [-776.4, 426.05]],
    ),
    (
        Mat::Rose,
        &[
            [-778.2, 426.85],
            [-774.0, 425.3],
            [-773.7, 426.25],
            [-777.4, 427.8],
        ],
    ),
    (
        Mat::BlueCloth,
        &[
            [-777.35, 428.3],
            [-777.2, 427.8],
            [-773.6, 426.4],
            [-773.5, 427.3],
            [-775.0, 427.95],
        ],
    ),
    (
        Mat::Sage,
        &[
            [-773.8, 425.15],
            [-772.8, 425.05],
            [-772.1, 425.95],
            [-773.3, 427.2],
        ],
    ),
    (
        Mat::Rose,
        &[[-772.6, 425.0], [-771.2, 424.95], [-772.0, 425.9]],
    ),
    (
        Mat::Rose,
        &[
            [-764.5, 424.4],
            [-759.9, 424.2],
            [-759.5, 425.1],
            [-761.6, 426.3],
        ],
    ),
    (
        Mat::BlueCloth,
        &[
            [-764.4, 424.6],
            [-761.8, 426.25],
            [-762.9, 426.2],
            [-764.0, 425.15],
        ],
    ),
    (
        Mat::BlueCloth,
        &[[-759.8, 424.15], [-758.7, 424.1], [-759.4, 425.0]],
    ),
];
/// The white posts that bend, along the outer edge.
const POSTS: [Vec2; 9] = [
    vec2(-794.7, 427.8),
    vec2(-793.2, 428.2),
    vec2(-787.6, 428.9),
    vec2(-785.0, 428.85),
    vec2(-782.5, 428.75),
    vec2(-780.0, 428.6),
    vec2(-777.5, 428.3),
    vec2(-773.6, 427.1),
    vec2(-772.2, 426.1),
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    for island in ISLANDS {
        s.lay(tile, Mat::WhitePaint, island, 5);
    }
    for (mat, shape) in SHAPES {
        // Each is drawn in a little from its edges, which leaves the lines.
        let middle = shape.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / shape.len() as f32;
        let inner: Vec<[f32; 2]> = shape
            .iter()
            .map(|&p| {
                (middle
                    + (Vec2::from(p) - middle) * (1.0 - 0.1 / middle.distance(p.into()).max(0.2)))
                .into()
            })
            .collect();
        s.lay(tile, mat, &inner, 6);
    }
}

pub fn build(m: &mut Model) {
    let slab = map::ground(BEAR);
    let turned = |half: f32| {
        Model::band(
            BEAR - Vec2::from_angle(0.18) * half,
            BEAR + Vec2::from_angle(0.18) * half,
            half * 2.0,
        )
    };
    m.solid(Mat::Concrete, turned(1.0), slab - 0.4, slab + 0.1);
    m.edge(
        BEAR - Vec2::X * 0.6,
        BEAR + Vec2::X * 0.6,
        1.2,
        slab,
        slab + 1.8,
    );
    let wave = map::ground((WAVE[0] + WAVE[1]) / 2.0);
    m.edge(WAVE[0], WAVE[1], 0.6, wave - 0.2, wave + 0.75);

    m.group("red-wall");
    stair_wall::build(m);
}

pub fn draw(s: &mut Scene) {
    s.group("sculpture-bear");
    bear(s);
    s.group("sculpture-wave");
    wave(s);
    s.group("sculpture-bee");
    bee(s);
    s.group("red-wall");
    stair_wall::draw(s);
    s.group("park-sign");
    sign(s);
    s.group("bollards");
    for at in POSTS {
        s.mat(Mat::Trim)
            .block(up(at, 0.45), Vec3::X, Vec3::new(0.08, 0.9, 0.08));
        s.mat(Mat::Charcoal)
            .block(up(at, 0.02), Vec3::X, Vec3::new(0.2, 0.04, 0.2));
    }
}

/// A black bear that sits, facing the avenue. From the chest up it is painted as a night sky.
fn bear(s: &mut Scene) {
    let foot = map::ground(BEAR) + 0.1;
    let at = |x: f32, y: f32, z: f32| Vec3::new(BEAR.x + x, foot + y, BEAR.y + z);
    s.tinted(0x17171A, |batch| {
        batch.tuft(at(0.0, 0.42, -0.2), Vec3::new(0.52, 0.45, 0.5));
        for side in [-1.0, 1.0] {
            batch.tuft(at(side * 0.42, 0.26, 0.12), Vec3::new(0.2, 0.26, 0.42));
            batch.tuft(at(side * 0.46, 0.12, 0.55), Vec3::new(0.15, 0.13, 0.24));
            batch.tuft(at(side * 0.2, 0.42, 0.34), Vec3::new(0.13, 0.45, 0.14));
            batch.tuft(at(side * 0.2, 0.08, 0.5), Vec3::new(0.14, 0.09, 0.2));
        }
        batch.tuft(at(0.0, 1.32, 0.56), Vec3::new(0.07, 0.05, 0.05));
    });
    s.tinted(0x2C6FB3, |batch| {
        batch.tuft(at(0.0, 0.88, -0.08), Vec3::new(0.47, 0.5, 0.42));
        batch.tuft(at(0.0, 1.38, 0.12), Vec3::new(0.3, 0.29, 0.31));
        batch.tuft(at(0.0, 1.3, 0.38), Vec3::new(0.15, 0.13, 0.2));
        for side in [-1.0, 1.0] {
            batch.tuft(at(side * 0.23, 1.64, 0.04), Vec3::new(0.1, 0.11, 0.06));
        }
    });
    // Stars and moons flush against the bear's painted cobalt-blue chest, shoulders and back (IMG_7081).
    for i in 0..26 {
        let (turn, y) = (i as f32 * 2.4, 0.66 + (i % 9) as f32 * 0.065);
        let level = ((y - 0.88) / 0.5_f32).clamp(-0.88, 0.88);
        let round = (1.0 - level * level).sqrt();
        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
        // Embed inner half into the torso ellipsoid and tilt to the local surface normal so no star floats.
        let p = at(way.x * 0.462 * round, y, -0.08 + way.z * 0.412 * round);
        let surf_n = Vec3::new(way.x * round / 0.47, level / 0.5, way.z * round / 0.42).normalize();
        let (rgb, size) = if i % 4 == 0 {
            (0xEDEBDD, 0.095)
        } else {
            (0xE9C23A, 0.072)
        };
        let tangent_u = Vec3::Y.cross(surf_n).normalize_or(Vec3::X);
        let tangent_v = surf_n.cross(tangent_u).normalize();
        s.tinted(rgb, |batch| {
            for lean in [0.0_f32, TAU / 8.0] {
                let along = tangent_u * lean.cos() + tangent_v * lean.sin();
                batch.tilted_block(
                    p,
                    along,
                    surf_n.cross(along).normalize(),
                    Vec3::new(size, size, 0.022),
                );
            }
        });
    }
    for side in [-1.0, 1.0] {
        s.tinted(0x101012, |batch| {
            batch.tuft(at(side * 0.12, 1.46, 0.38), Vec3::splat(0.035))
        });
    }
    s.mat(Mat::Steel)
        .block(at(0.0, 0.015, 0.86), Vec3::X, Vec3::new(0.3, 0.03, 0.16));
}

/// One sheet of pink steel that waves, and curls to the ground at both ends.
fn wave(s: &mut Scene) {
    const LINE: [[f32; 2]; 13] = [
        [-0.86, 0.0],
        [-0.97, 0.16],
        [-0.98, 0.34],
        [-0.85, 0.5],
        [-0.62, 0.55],
        [-0.34, 0.49],
        [0.0, 0.4],
        [0.32, 0.38],
        [0.6, 0.45],
        [0.82, 0.46],
        [0.96, 0.34],
        [0.98, 0.16],
        [0.9, 0.0],
    ];
    let (middle, along) = ((WAVE[0] + WAVE[1]) / 2.0, (WAVE[1] - WAVE[0]).normalize());
    let base = map::ground(middle);
    let at = |[u, y]: [f32; 2]| Vec3::new(middle.x + along.x * u, base + y, middle.y + along.y * u);
    let side = Vec3::new(-along.y, 0.0, along.x);
    s.tinted(0xC47C9C, |batch| {
        for w in LINE.windows(2) {
            let (a, b) = (at(w[0]), at(w[1]));
            let way = (b - a).normalize();
            batch.tilted_block(
                (a + b) / 2.0,
                way,
                side.cross(way).normalize(),
                Vec3::new(a.distance(b) + 0.015, 0.025, 0.66),
            );
        }
    });
}

/// A fat bee of painted gourd or metal on a cord, with a flower on its hat.
fn bee(s: &mut Scene) {
    let at = |x: f32, y: f32, z: f32| up(BEE, 2.0 + y) + Vec3::new(x, 0.0, z);
    s.tinted(0xE0A918, |batch| {
        batch.tuft(at(0.0, 0.0, 0.0), Vec3::new(0.26, 0.3, 0.26))
    });
    s.tinted(0x1A191B, |batch| {
        for y in [-0.15_f32, 0.08] {
            let wide = 0.275 * (1.0 - (y / 0.32).powi(2)).sqrt() + 0.01;
            batch.tuft(at(0.0, y, 0.0), Vec3::new(wide, 0.055, wide));
        }
        batch.tuft(at(0.0, 0.32, 0.0), Vec3::new(0.17, 0.12, 0.17));
        batch.block(at(0.0, 0.66, 0.0), Vec3::X, Vec3::new(0.015, 0.5, 0.015));
    });
    for side in [-1.0, 1.0] {
        let along = Vec3::new(side * 0.45, -0.8, 0.35).normalize();
        s.tinted(0xE6E6E2, |batch| {
            batch.tilted_block(
                at(side * 0.27, 0.02, 0.1),
                along,
                along.cross(Vec3::Z).normalize(),
                Vec3::new(0.42, 0.02, 0.2),
            )
        });
        s.tinted(0xF2F2EE, |batch| {
            batch.tuft(at(side * 0.08, 0.32, 0.15), Vec3::splat(0.04))
        });
    }
    s.tinted(0x3C6FC0, |batch| {
        for i in 0..5 {
            let turn = Vec2::from_angle(i as f32 * TAU / 5.0) * 0.06;
            batch.tuft(at(turn.x, 0.44, turn.y), Vec3::new(0.045, 0.02, 0.045));
        }
    });
}

pub(super) fn strokes(letter: char) -> &'static [[f32; 4]] {
    match letter {
        'G' => &[
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 4.0],
            [0.0, 4.0, 2.0, 4.0],
            [2.0, 4.0, 2.0, 2.0],
            [2.0, 2.0, 1.1, 2.0],
        ],
        'H' => &[
            [0.0, 0.0, 0.0, 4.0],
            [2.0, 0.0, 2.0, 4.0],
            [0.0, 2.0, 2.0, 2.0],
        ],
        'I' => &[[1.0, 0.0, 1.0, 4.0]],
        'N' => &[
            [0.0, 4.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 4.0],
            [2.0, 4.0, 2.0, 0.0],
        ],
        'S' => &[
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 2.0],
            [0.0, 2.0, 2.0, 2.0],
            [2.0, 2.0, 2.0, 4.0],
            [2.0, 4.0, 0.0, 4.0],
        ],
        'T' => &[[0.0, 0.0, 2.0, 0.0], [1.0, 0.0, 1.0, 4.0]],
        _ => &[],
    }
}
/// Straight strokes on the two faces of the plate. Leave bridges to hold the counters.
fn stencil(s: &mut Scene, center: Vec3, right: Vec3, normal: Vec3) {
    let batch = s.mat(Mat::Charcoal);
    for (i, letter) in "WASHINGTON PARK".chars().enumerate() {
        let cuts: &[[f32; 4]] = match letter {
            'W' => &[
                [0., 0., 0.45, 4.],
                [0.45, 4., 1., 1.9],
                [1., 1.9, 1.55, 4.],
                [1.55, 4., 2., 0.],
            ],
            'A' => &[[0., 4., 1., 0.], [1., 0., 2., 4.], [0.38, 2.6, 1.02, 2.6]],
            'O' => &[
                [0., 0., 0., 4.],
                [2., 0., 2., 4.],
                [0., 0., 0.7, 0.],
                [1.3, 0., 2., 0.],
                [0., 4., 0.7, 4.],
                [1.3, 4., 2., 4.],
            ],
            'P' => &[
                [0., 4., 0., 0.],
                [0., 0., 2., 0.],
                [2., 0., 2., 2.],
                [2., 2., 1., 2.],
            ],
            'R' => &[
                [0., 4., 0., 0.],
                [0., 0., 2., 0.],
                [2., 0., 2., 2.],
                [2., 2., 1., 2.],
                [1., 2., 2., 4.],
            ],
            'K' => &[[0., 0., 0., 4.], [0., 2.3, 2., 0.], [0.7, 1.55, 2., 4.]],
            _ => strokes(letter),
        };
        let at = |x: f32, y: f32| {
            center + right * ((i as f32 - 7.) * 3.2 + x - 1.) * 0.025 + Vec3::Y * (2. - y) * 0.025
        };
        for &[x, y, u, v] in cuts {
            let (a, b) = (at(x, y), at(u, v));
            let end = (b - a).normalize() * 0.007;
            let side = normal.cross(end);
            batch.quad(
                [
                    a - end - side,
                    a - end + side,
                    b + end + side,
                    b + end - side,
                ],
                normal,
            );
        }
    }
}

/// The foot of the fan is about six cap bricks back from Washington Avenue.
/// Distances along the wall are relative to the street end (IMG_0063, IMG_7102, 7110, 7111).
fn sign(s: &mut Scene) {
    let [a, b] = stair_wall::ENDS;
    let right = (b - a).normalize();
    let out = Vec3::new(-right.y, 0.0, right.x);
    let level = Vec3::new(right.x, 0.0, right.y);
    let top = stair_wall::sign_base();
    let place =
        |u: f32, y: f32, forward: f32| Vec3::new(b.x, top + y, b.y) + level * u + out * forward;
    const PINK: u32 = 0xD82068;
    const BLUE: u32 = 0x2C74A8;
    const PANEL: u32 = 0xB89F74;
    const HALF_D: f32 = 0.095;
    let foot = -0.55;
    // Two thin faces with a gap between them: cerulean blue street face (+out), hot pink park face (-out).
    let width = 1.23;
    let center = foot - 0.82 - width / 2.0;
    for (way, rgb) in [(1.0_f32, BLUE), (-1.0, PINK)] {
        s.tinted(rgb, |batch| {
            batch.block(
                place(center, 0.087, 0.03 * way),
                level,
                Vec3::new(width, 0.174, 0.012),
            )
        });
        stencil(s, place(center, 0.087, 0.038 * way), level * way, out * way);
    }
    // Rectified from 7110. Nine rays including the bottom and the sloping right edge.
    const TIPS: [[f32; 2]; 9] = [
        [-0.82, 0.0],
        [-0.82, 0.285],
        [-0.82, 0.56],
        [-0.59, 0.65],
        [-0.36, 0.74],
        [-0.18, 0.93],
        [0.0, 1.13],
        [0.185, 0.985],
        [0.4, 0.85],
    ];
    let tip = |i: usize, share: f32, forward: f32| {
        place(foot + TIPS[i][0] * share, TIPS[i][1] * share, forward)
    };
    for i in 0..TIPS.len() - 1 {
        s.tinted(PANEL, |batch| {
            for way in [1.0_f32, -1.0] {
                let d = (HALF_D - 0.035) * way;
                batch.triangle(
                    [tip(i, 0.0, d), tip(i, 1.0, d), tip(i + 1, 1.0, d)],
                    out * way,
                );
            }
        });
    }

    // Hot-pink deep sculptural outer rim shroud wrapping the full perimeter of the fan cabinet (IMG_0063).
    s.tinted(PINK, |batch| {
        for i in 0..TIPS.len() - 1 {
            let f0 = tip(i, 1.0, HALF_D);
            let f1 = tip(i + 1, 1.0, HALF_D);
            let b0 = tip(i, 1.0, -HALF_D);
            let b1 = tip(i + 1, 1.0, -HALF_D);
            let edge = (f1 - f0).normalize();
            let mut n = edge.cross(out).normalize();
            if n.dot(f0 - tip(0, 0.0, HALF_D)) < 0.0 {
                n = -n;
            }
            batch.quad([f0, f1, b1, b0], n);
        }
        for &(idx, flip) in &[(0usize, -1.0_f32), (TIPS.len() - 1, 1.0)] {
            let f0 = tip(idx, 0.0, HALF_D);
            let f1 = tip(idx, 1.0, HALF_D);
            let b0 = tip(idx, 0.0, -HALF_D);
            let b1 = tip(idx, 1.0, -HALF_D);
            let edge = (f1 - f0).normalize();
            let n = (edge.cross(out) * flip).normalize();
            batch.quad([f0, f1, b1, b0], n);
        }
    });

    // Front (+out) cerulean-blue ribs and back (-out) hot-pink ribs.
    let bar = |s: &mut Scene, rgb: u32, p0: Vec3, p1: Vec3| {
        let along = (p1 - p0).normalize();
        s.tinted(rgb, |batch| {
            batch.tilted_block(
                (p0 + p1) * 0.5,
                along,
                out.cross(along).normalize(),
                Vec3::new(p0.distance(p1) + 0.03, 0.035, 0.032),
            )
        });
    };
    for &(rgb, fwd) in &[(BLUE, HALF_D), (PINK, -HALF_D)] {
        for i in 0..TIPS.len() {
            bar(s, rgb, tip(i, 0.0, fwd), tip(i, 1.0, fwd));
            if i + 1 < TIPS.len() {
                bar(s, rgb, tip(i, 1.0, fwd), tip(i + 1, 1.0, fwd));
                bar(s, rgb, tip(i, 0.70, fwd), tip(i + 1, 0.70, fwd));
            }
        }
    }

    // Municipal black slatted round trash bin and green/white BUS STOP sign beside the sign wall (IMG_0063).
    let bin = b + right * 0.95 - Vec2::new(-right.y, right.x) * 1.15;
    let bin_g = map::ground(bin);
    let metal = s.mat(Mat::Metal);
    for k in 0..16 {
        let ang = k as f32 * TAU / 16.0;
        let off = Vec3::new(ang.cos() * 0.27, 0.0, ang.sin() * 0.27);
        metal.block(
            Vec3::new(bin.x, bin_g + 0.44, bin.y) + off,
            Vec3::new(-ang.sin(), 0.0, ang.cos()),
            Vec3::new(0.032, 0.84, 0.018),
        );
    }
    for y in [0.08_f32, 0.44, 0.84] {
        for k in 0..12 {
            let a0 = k as f32 * TAU / 12.0;
            let a1 = (k + 1) as f32 * TAU / 12.0;
            let p0 = Vec3::new(bin.x + a0.cos() * 0.28, bin_g + y, bin.y + a0.sin() * 0.28);
            let p1 = Vec3::new(bin.x + a1.cos() * 0.28, bin_g + y, bin.y + a1.sin() * 0.28);
            let way = (p1 - p0).normalize();
            metal.tilted_block(
                (p0 + p1) * 0.5,
                way,
                Vec3::Y,
                Vec3::new(p0.distance(p1) + 0.01, 0.035, 0.025),
            );
        }
    }
    let stop_p = b + right * 0.35 - Vec2::new(-right.y, right.x) * 0.85;
    let stop_g = map::ground(stop_p);
    s.tinted(0x28382B, |batch| {
        batch.block(
            Vec3::new(stop_p.x, stop_g + 1.15, stop_p.y),
            level,
            Vec3::new(0.045, 2.35, 0.045),
        );
    });
    s.tinted(0xECECE8, |batch| {
        batch.block(
            Vec3::new(stop_p.x, stop_g + 2.15, stop_p.y),
            level,
            Vec3::new(0.32, 0.46, 0.014),
        );
    });
    s.tinted(0x1E6B42, |batch| {
        batch.block(
            Vec3::new(stop_p.x, stop_g + 2.26, stop_p.y) + out * 0.008,
            level,
            Vec3::new(0.28, 0.16, 0.006),
        );
    });
    s.tinted(0x264A78, |batch| {
        batch.block(
            Vec3::new(stop_p.x, stop_g + 2.06, stop_p.y) + out * 0.008,
            level,
            Vec3::new(0.28, 0.14, 0.006),
        );
    });
}

/// Where no tree may grow.
pub fn taken(p: Vec2) -> bool {
    p.distance(BEAR) < 1.6 || contains(&rect([-798.0, 421.9, -776.0, 424.0]), p)
}
