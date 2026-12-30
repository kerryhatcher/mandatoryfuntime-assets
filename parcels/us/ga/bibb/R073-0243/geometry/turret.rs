//! The round turret on the corner, and the open porch under it.

use super::*;

const MIDDLE: [f32; 2] = [-64.2, -1.5];
const RADIUS: f32 = 1.6;
/// Where the walls and the roof stop inside the turret: the x on the front, and the z on the east side.
pub const CUT: [f32; 2] = [-64.7, -1.0];
pub const COLUMN: Vec2 = vec2(-63.35, -2.65);
/// The arches of the porch: half the width of the circle, and the height of its middle.
const ARCH: (f32, f32) = (1.55, 0.72);

pub fn draw(s: &mut Scene) {
    let sides = 28;
    // Rough granite that spreads out from the corner, then brick, then a band of white windows, and slates.
    lathe(
        s,
        GRANITE,
        MIDDLE,
        &[
            (2.35, 0.6),
            (2.5, 1.15),
            (2.85, 1.35),
            (2.9, 1.5),
            (3.25, 1.58),
            (3.3, 1.72),
            (3.62, 1.74),
        ],
        sides,
        0.0,
    );
    lathe(
        s,
        PALE,
        MIDDLE,
        &[(3.6, 1.82), (3.84, 1.82), (3.86, RADIUS)],
        sides,
        0.0,
    );
    lathe(s, BRICK, MIDDLE, &[(3.8, RADIUS), (10.9, RADIUS)], sides, 0.0);
    lathe(
        s,
        DARK,
        MIDDLE,
        &[
            (6.98, RADIUS),
            (7.0, RADIUS + 0.05),
            (7.1, RADIUS + 0.05),
            (7.12, RADIUS),
        ],
        sides,
        0.0,
    );
    lathe(
        s,
        PIPE,
        MIDDLE,
        &[
            (10.8, RADIUS),
            (10.88, RADIUS + 0.14),
            (11.0, RADIUS + 0.16),
            (11.06, RADIUS),
        ],
        sides,
        0.0,
    );
    lathe(
        s,
        WHITE,
        MIDDLE,
        &[
            (11.02, RADIUS + 0.06),
            (11.15, RADIUS + 0.06),
            (11.17, RADIUS),
            (12.25, RADIUS),
            (12.3, RADIUS + 0.1),
            (12.48, RADIUS + 0.14),
        ],
        sides,
        0.0,
    );
    lathe(
        s,
        SLATE,
        MIDDLE,
        &[
            (12.42, 0.05),
            (12.44, RADIUS + 0.24),
            (13.0, 1.42),
            (14.3, 0.82),
            (15.9, 0.12),
        ],
        sides,
        0.0,
    );
    lathe(
        s,
        C(0x8c3a30),
        MIDDLE,
        &[
            (15.7, 0.17),
            (15.9, 0.14),
            (16.3, 0.06),
            (16.34, 0.13),
            (16.48, 0.13),
            (16.6, 0.01),
        ],
        10,
        0.0,
    );
    let ([x, z], r) = (MIDDLE, RADIUS);
    let face = |a: f32| {
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        Face::new(Vec3::new(x, 0.0, z) + out * (r - 0.04), out)
    };
    for i in 0..12 {
        let f = face(i as f32 * TAU / 12.0);
        slab(s, C(0x232a35), f, [-0.29, 0.29], [11.3, 12.1], [-0.1, 0.05]);
    }
    // Two tall windows on each floor: one to the street, one to the east.
    for a in [-FRAC_PI_4 * 2.25, -FRAC_PI_4 * 0.1] {
        let f = face(a);
        for [foot, top] in [[3.98, 6.4], [7.6, 9.75]] {
            window(s, f.moved(0.0, 0.0, 0.03), 0.0, 0.36, [foot, top]);
            slab(s, GRANITE, f, [-0.52, 0.52], [top + 0.1, top + 0.42], [-0.1, 0.13]);
            slab(s, PALE, f, [-0.52, 0.52], [foot - 0.2, foot - 0.04], [-0.1, 0.15]);
        }
    }
    porch(s);
}

fn porch(s: &mut Scene) {
    // A flat ceiling over the recess, and the arches of granite on both sides.
    let ceiling = Vec3::new(-64.5, -300.0, -1.8);
    let p = |x: f32, z: f32| Vec3::new(x, LINTEL - 0.04, z);
    sheet3(
        s,
        C(0xd8d2c4),
        &[
            p(PORCH[0], NORTH),
            p(EAST, NORTH),
            p(EAST, PORCH[1]),
            p(PORCH[0], PORCH[1]),
        ],
        ceiling,
    );
    let front = Face::new(Vec3::new(PORCH[0], 0.0, NORTH), Vec3::NEG_Z);
    let side = Face::new(Vec3::new(EAST, 0.0, PORCH[1]), Vec3::X);
    // Along the front the pier is at zero and the column is to the left. On the side it is to the right.
    arcade(s, front, -1.0, EAST - PORCH[0]);
    arcade(s, side, 1.0, PORCH[1] - NORTH);
    let y = 1.7;
    lathe(
        s,
        WHITE,
        COLUMN.into(),
        &[
            (FLOOR, 0.2),
            (FLOOR + 0.2, 0.2),
            (FLOOR + 0.25, 0.14),
            (0.1, 0.13),
            (0.12, 0.17),
            (0.2, 0.17),
            (0.22, 0.12),
            (y - 0.45, 0.115),
            (y - 0.42, 0.16),
            (y - 0.38, 0.13),
            (y - 0.1, 0.21),
            (y, 0.24),
        ],
        14,
        0.0,
    );
    cube(
        s,
        GRANITE,
        [COLUMN.x - 0.24, COLUMN.x + 0.24],
        [y, LINTEL],
        [COLUMN.y - 0.24, COLUMN.y + 0.24],
    );
    door(s);
}

/// The wall over an arch that springs from a pier at `u = 0` and comes down on the column `wide` metres along.
fn arcade(s: &mut Scene, f: Face, way: f32, wide: f32) {
    let (r, middle) = ARCH;
    let steps = 14;
    let curve = |t: f32| middle + (r * r - (t - r) * (t - r)).max(0.0).sqrt();
    let end = wide - 0.02;
    for i in 0..steps {
        let (a, b) = (end * i as f32 / steps as f32, end * (i + 1) as f32 / steps as f32);
        prism(
            s,
            GRANITE,
            f,
            &[
                [way * a, curve(a)],
                [way * b, curve(b)],
                [way * b, LINTEL],
                [way * a, LINTEL],
            ],
            [-0.42, 0.0],
        );
    }
    // Rough stones round the arch, stepped into the brick, and the pier they stand on.
    for i in 0..9 {
        let a = PI * (0.02 + i as f32 * 0.085);
        let at = |r1: f32| [way * (r - r1 * a.cos()), middle + r1 * a.sin()];
        let next = PI * (0.02 + (i + 1) as f32 * 0.085) - 0.02;
        let after = |r1: f32| [way * (r - r1 * next.cos()), middle + r1 * next.sin()];
        let out = if i % 2 == 0 { 0.62 } else { 0.48 };
        if after(r)[0].abs() < wide {
            prism(
                s,
                if i % 2 == 0 { GRANITE } else { PALE },
                f,
                &[at(r), after(r), after(r + out), at(r + out)],
                [0.0, 0.09],
            );
        }
    }
    let pier = [-(way * 0.45), 0.0];
    ashlar(s, f, [pier[0].min(pier[1]), pier[0].max(pier[1])], [FOOT, middle], 0.05);
}

/// Double doors in the back of the porch, under a light with coloured glass.
fn door(s: &mut Scene) {
    let f = Face::new(Vec3::new(-64.7, 0.0, PORCH[1]), Vec3::NEG_Z);
    let green = C(0x5c5a45);
    slab(s, WHITE, f, [-1.0, 1.0], [FLOOR, 2.0], [0.0, 0.06]);
    slab(s, green, f, [-0.85, 0.85], [FLOOR, 0.85], [0.06, 0.1]);
    slab(s, C(0x36352a), f, [-0.012, 0.012], [FLOOR, 0.85], [0.1, 0.11]);
    panel(s, C(0x4a6470), f, [-0.8, 0.8], [1.05, 1.85], 0.07);
    for (u, r) in [(-0.45, 0.16), (0.0, 0.24), (0.45, 0.16)] {
        ring(s, C(0xb98d4e), f, [u, 1.45], r - 0.04, r, [0.07, 0.085]);
    }
    for way in [-1.0, 1.0] {
        let u = way * 0.43;
        panel(s, M(Mat::Glass), f, [u - 0.28, u + 0.28], [-0.45, 0.6], 0.11);
        slab(s, C(0x6f6c55), f, [u - 0.28, u + 0.28], [-1.4, -0.7], [0.1, 0.12]);
        slab(
            s,
            C(0xb08d3f),
            f,
            [way * 0.09 - 0.02, way * 0.09 + 0.02],
            [-0.7, -0.45],
            [0.1, 0.16],
        );
    }
    let at = Vec3::new(-64.6, 0.0, -1.8);
    lathe(
        s,
        M(Mat::SignGlow),
        [at.x, at.z],
        &[(2.2, 0.02), (2.28, 0.13), (2.42, 0.16), (2.55, 0.13), (2.62, 0.03)],
        10,
        0.0,
    );
    cube(
        s,
        PIPE,
        [at.x - 0.02, at.x + 0.02],
        [2.6, LINTEL],
        [at.z - 0.02, at.z + 0.02],
    );
}
