//! The iron fence on the street, the cannon, the brick walks, and the garden with its hedges.

use super::*;

/// Where the walk from the street goes through the fence.
const GATE: f32 = -432.4;
const STREET: f32 = -7.9;
const FENCES: [[Vec2; 2]; 2] = [
    [vec2(-436.0, STREET), vec2(GATE - 0.85, STREET)],
    [vec2(GATE + 0.85, STREET), vec2(-416.8, STREET)],
];
const CANNON: Vec2 = vec2(-429.2, -3.2);

const WALKS: [(&[Vec2], f32); 3] = [
    (&[vec2(GATE, -10.6), vec2(GATE, -1.2), vec2(-431.3, 0.0)], 1.7),
    (&[vec2(-431.3, -0.6), vec2(-422.8, -0.4), vec2(-422.4, 17.4)], 1.2),
    (&[vec2(-427.4, 27.4), vec2(-427.4, 47.6)], 1.2),
];
/// The grass before the house, beside it, and round the garden.
const LAWNS: [[f32; 4]; 3] = [
    [-436.4, -9.6, -416.4, 5.0],
    [-423.8, 5.0, -416.4, 28.0],
    [-433.6, 26.0, -416.4, 49.0],
];
/// The hedges of the garden, as their lowest x and z and their highest.
const HEDGES: [[f32; 4]; 8] = [
    [-425.4, 37.8, -422.6, 38.4],
    [-421.4, 37.8, -418.8, 38.4],
    [-425.4, 38.4, -424.8, 41.0],
    [-419.4, 38.4, -418.8, 41.0],
    [-425.4, 42.4, -424.8, 45.0],
    [-419.4, 42.4, -418.8, 45.0],
    [-425.4, 45.0, -422.6, 45.6],
    [-421.4, 45.0, -418.8, 45.6],
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    for lawn in LAWNS {
        s.lay(tile, Mat::Lawn, &rect(lawn), 1);
    }
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::RedPaver, line, wide, 2);
    }
    s.lay(tile, Mat::RedPaver, &rect([-424.6, 38.5, -419.6, 44.9]), 2);
    s.lay(tile, Mat::Mulch, &rect([-423.8, 39.4, -420.4, 44.0]), 3);
}

pub fn draw(s: &mut Scene) {
    for line in FENCES {
        fence(s, line);
    }
    cannon(s);
    for [x0, z0, x1, z1] in HEDGES {
        let y = map::ground(vec2((x0 + x1) / 2.0, (z0 + z1) / 2.0));
        cube(s, M(Mat::DarkLeaf), [x0, x1], [y - 0.5, y + 0.65], [z0, z1]);
    }
    shrub(s, vec2(-422.0, 41.7), 0.55, Mat::DarkLeaf);
    // The steps from the sidewalk follow the ground.
    for i in 0..4 {
        let p = vec2(GATE, STREET - 1.75 + i as f32 * 0.38);
        s.mat(Mat::RedBrick)
            .block(up(p, -0.12), Vec3::X, Vec3::new(1.7, 0.42, 0.38));
    }
}

/// Cast iron on a stone curb: loops in the shape of an eight under a row of leaves, between posts with knobs.
fn fence(s: &mut Scene, [a, b]: [Vec2; 2]) {
    let bays = (a.distance(b) / 2.3).round().max(1.0) as usize;
    let post = |s: &mut Scene, p: Vec2, thick: f32| {
        let y = map::ground(p);
        lathe(
            s,
            BLACK,
            p.into(),
            &[
                (y - 0.2, thick),
                (y + 0.42, thick),
                (y + 0.46, thick * 0.6),
                (y + 1.25, thick * 0.55),
                (y + 1.3, thick * 0.95),
                (y + 1.4, thick * 0.4),
                (y + 1.52, thick * 0.8),
                (y + 1.68, 0.01),
            ],
            8,
            0.0,
        );
    };
    for i in 0..=bays {
        post(
            s,
            a.lerp(b, i as f32 / bays as f32),
            if i == 0 || i == bays { 0.13 } else { 0.09 },
        );
    }
    for i in 0..bays {
        let (p, q) = (
            a.lerp(b, i as f32 / bays as f32),
            a.lerp(b, (i + 1) as f32 / bays as f32),
        );
        let middle = (p + q) / 2.0;
        let f = Face::new(up(middle, 0.0), Vec3::NEG_Z);
        let half = p.distance(q) / 2.0 - 0.06;
        slab(
            s,
            C(0xb7b0a2),
            f,
            [-half - 0.06, half + 0.06],
            [-0.4, 0.16],
            [-0.14, 0.14],
        );
        for v in [0.24, 0.92] {
            slab(s, BLACK, f, [-half, half], [v, v + 0.04], [-0.02, 0.02]);
        }
        let count = (half * 2.0 / 0.32) as usize;
        for k in 0..count {
            let u = -half + (k as f32 + 0.5) * half * 2.0 / count as f32;
            ring(s, BLACK, f, [u, 0.42], 0.1, 0.145, [-0.015, 0.015]);
            ring(s, BLACK, f, [u, 0.71], 0.1, 0.145, [-0.015, 0.015]);
            prism(
                s,
                BLACK,
                f,
                &[
                    [u - 0.09, 0.96],
                    [u + 0.09, 0.96],
                    [u + 0.13, 1.08],
                    [u, 1.24],
                    [u - 0.13, 1.08],
                ],
                [-0.015, 0.015],
            );
        }
    }
}

/// An iron gun on a rough stone, which points at the street.
fn cannon(s: &mut Scene) {
    let y = map::ground(CANNON);
    let stone = C(0xa7a298);
    lathe(
        s,
        stone,
        CANNON.into(),
        &[(y - 0.3, 0.68), (y + 0.95, 0.4)],
        4,
        FRAC_PI_4,
    );
    let f = Face::new(Vec3::new(CANNON.x, y + 1.08, CANNON.y), Vec3::NEG_Z);
    for (r, d) in [
        (0.19, [-0.75, 0.15]),
        (0.155, [0.15, 1.25]),
        (0.18, [1.25, 1.4]),
        (0.08, [-0.95, -0.75]),
    ] {
        prism(s, C(0x8b8b80), f, &circle(0.0, 0.0, r, 0.0, TAU, 14), d);
    }
    disc(s, C(0x0c0c0c), f, [0.0, 0.0], 0.09, 1.41);
}
