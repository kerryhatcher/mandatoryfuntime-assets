//! The walls of the main house, its columns, and the beam they carry.

use super::*;

/// The rail of the balcony over the front door, from the wall and back to it: along the front, and out from it.
pub const BALCONY: [[f32; 2]; 8] = [
    [-1.36, 0.0],
    [-1.36, 0.6],
    [-1.22, 0.86],
    [-0.96, 0.95],
    [0.96, 0.95],
    [1.22, 0.86],
    [1.36, 0.6],
    [1.36, 0.0],
];

/// A sash window with a pair of shutters open at its sides.
pub fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.08, u + half + 0.08],
        [foot, top + 0.08],
        [0.0, 0.05],
    );
    let middle = (foot + top) / 2.0;
    for v in [[foot + 0.07, middle - 0.03], [middle + 0.03, top - 0.05]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.05, u + half - 0.05], v, 0.055);
        for i in 1..3 {
            let at = u - half + i as f32 * half * 2.0 / 3.0;
            slab(s, WHITE, f, [at - 0.012, at + 0.012], v, [0.055, 0.065]);
        }
        let at = (v[0] + v[1]) / 2.0;
        slab(
            s,
            WHITE,
            f,
            [u - half + 0.05, u + half - 0.05],
            [at - 0.012, at + 0.012],
            [0.055, 0.064],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.12, u + half + 0.12],
        [foot - 0.12, foot],
        [0.0, 0.08],
    );
    for way in [-1.0, 1.0] {
        shutter(s, f, u + way * (half + 0.1 + half * 0.55), half * 0.52, [foot, top]);
    }
}

pub fn shutter(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(s, GREEN, f, [u - half, u + half], [foot, top], [0.0, 0.05]);
    let count = ((top - foot) / 0.16) as usize;
    for i in 0..count {
        let v = foot + (i as f32 + 0.5) * (top - foot) / count as f32;
        slab(
            s,
            C(0x2b3932),
            f,
            [u - half + 0.06, u + half - 0.06],
            [v - 0.03, v + 0.03],
            [0.05, 0.06],
        );
    }
}

pub fn draw(s: &mut Scene) {
    // `u` of a face that looks east is `-z`.
    let front = Face::new(Vec3::new(FRONT, 0.0, MIDDLE), Vec3::X);
    let back = Face::new(Vec3::new(BACK, 0.0, MIDDLE), -Vec3::X);
    for (f, half) in [(front, 8.0), (back, 8.0)] {
        for way in [-1.0, 1.0] {
            let u = way * (half - 0.3);
            slab(
                s,
                STUCCO,
                f,
                [u - 0.3, u + 0.3],
                [if f.out.x > 0.0 { FLOOR } else { 44.6 }, 48.0],
                [0.0, 0.06],
            );
        }
    }
    entrance(s, front);
    for p in columns() {
        column(s, p);
    }
    beam(s);
}

/// What is round the door of walnut: a fan of glass, tall narrow windows and four brackets, with an iron balcony over it.
fn entrance(s: &mut Scene, f: Face) {
    slab(s, WHITE, f, [-1.35, 1.35], [43.1, 44.95], [0.0, 0.04]);
    for u in [[-1.35, -0.6], [0.6, 1.35]] {
        slab(s, WHITE, f, u, [FLOOR, 43.1], [0.0, 0.04]);
    }
    slab(s, WHITE, f, [-0.76, 0.76], [43.1, 43.3], [0.04, 0.08]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [way * 0.68 - 0.08, way * 0.68 + 0.08],
            [FLOOR, 43.1],
            [0.04, 0.08],
        );
    }
    let line = |r: f32| arch(0.0, r, 43.32, r, 14);
    poly(s, M(Mat::Glass), f, &line(0.62), 0.05);
    band(s, WHITE, f, &line(0.62), &line(0.76), [0.04, 0.08]);
    ring(s, WHITE, f, [0.0, 43.32], 0.2, 0.24, [0.05, 0.065]);
    for i in 1..5 {
        let a = std::f32::consts::PI * i as f32 / 5.0;
        bar(
            s,
            WHITE,
            f,
            [0.23 * a.cos(), 43.32 + 0.23 * a.sin()],
            [0.62 * a.cos(), 43.32 + 0.62 * a.sin()],
            0.035,
            [0.05, 0.066],
        );
    }
    for way in [-1.0, 1.0] {
        panel(
            s,
            M(Mat::Glass),
            f,
            [way * 1.05 - 0.09, way * 1.05 + 0.09],
            [41.4, 44.2],
            0.05,
        );
        // The thin posts with scrolls that hold the balcony. Their feet stay close to the wall.
        for u in [way * 0.86, way * 1.24] {
            slab(s, WHITE, f, [u - 0.075, u + 0.075], [FLOOR, 43.4], [0.04, 0.08]);
            slab(s, SHADE, f, [u - 0.035, u + 0.035], [41.6, 43.2], [0.08, 0.085]);
            for (v, d) in [
                ([43.4, 43.75], 0.16),
                ([43.75, 44.15], 0.26),
                ([44.15, 44.6], 0.4),
                ([44.6, 44.95], 0.6),
            ] {
                slab(s, WHITE, f, [u - 0.075, u + 0.075], v, [0.04, d]);
            }
        }
    }
    slab(s, WHITE, f, [-1.42, 1.42], [44.95, 45.1], [0.0, 1.0]);
    slab(s, WHITE, f, [-1.34, 1.34], [44.85, 44.95], [0.0, 0.92]);
    // The French door and the balcony.
    slab(s, WHITE, f, [-0.6, 0.6], [47.35, 48.0], [0.0, 0.053]);
    panel(s, M(Mat::Glass), f, [-0.48, 0.48], [47.45, 47.9], 0.058);
    for way in [-1.0, 1.0] {
        shutter(s, f, way * 0.95, 0.31, [45.3, 47.9]);
    }
    // The rail bends round its ends.
    let at = |[u, d]: [f32; 2], y: f32| f.p(u, y, d);
    for w in BALCONY.windows(2) {
        let (a, b) = (at(w[0], 0.0), at(w[1], 0.0));
        let long = a.distance(b);
        let along = (b - a) / long;
        for (y, tall) in [(45.24, 0.03), (45.72, 0.02), (46.1, 0.04)] {
            block(
                s,
                IRON,
                (a + b) / 2.0 + Vec3::Y * y,
                along,
                Vec3::new(long + 0.02, tall, 0.035),
            );
        }
        let count = (long / 0.13).ceil() as usize;
        for i in 0..count {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            block(s, IRON, p + Vec3::Y * 45.65, along, Vec3::new(0.016, 0.86, 0.016));
        }
    }
}

/// A plain round column on a square foot.
fn column(s: &mut Scene, p: Vec2) {
    let spot = p.to_array();
    let square = |s: &mut Scene, r: f32, y: [f32; 2]| cube(s, WHITE, [p.x - r, p.x + r], y, [p.y - r, p.y + r]);
    square(s, 0.5, [FLOOR, FLOOR + 0.18]);
    lathe(
        s,
        WHITE,
        spot,
        &[
            (FLOOR + 0.18, 0.46),
            (FLOOR + 0.28, 0.46),
            (FLOOR + 0.34, 0.4),
            (43.0, 0.395),
            (47.55, 0.33),
            (47.56, 0.37),
            (47.62, 0.37),
            (47.63, 0.33),
            (47.78, 0.34),
            (47.88, 0.44),
        ],
        20,
        0.0,
    );
    square(s, 0.46, [47.88, 48.0]);
}

/// The beam over the columns: a plain band, a frieze with three-part blocks, and a deep cornice.
fn beam(s: &mut Scene) {
    let (z0, z1) = (MIDDLE - 10.9, MIDDLE + 10.9);
    let end = -766.5;
    for (r, y, paint) in [
        (0.36, [48.0, 48.5], WHITE),
        (0.41, [48.5, 48.58], WHITE),
        (0.35, [48.58, 49.3], SHADE),
        (0.5, [49.3, 49.42], WHITE),
    ] {
        cube(s, paint, [ROW - r, ROW + r], y, [z0 - r, z1 + r]);
        for z in [z0, z1] {
            cube(s, paint, [end, ROW - r], y, [z - r, z + r]);
        }
    }
    let (east, south, north) = (
        Face::new(Vec3::new(ROW + 0.35, 0.0, MIDDLE), Vec3::X),
        Face::new(Vec3::new(-758.3, 0.0, z1 + 0.35), Vec3::Z),
        Face::new(Vec3::new(-758.3, 0.0, z0 - 0.35), -Vec3::Z),
    );
    for (f, half, count) in [(east, 11.2, 31), (south, 8.1, 23), (north, 8.1, 23)] {
        for i in 0..count {
            let u = -half + 0.1 + (half - 0.1) * 2.0 * i as f32 / (count - 1) as f32;
            for at in [-0.12, 0.0, 0.12] {
                slab(
                    s,
                    WHITE,
                    f,
                    [u + at - 0.045, u + at + 0.045],
                    [48.6, 49.28],
                    [0.0, 0.04],
                );
            }
            slab(s, WHITE, f, [u - 0.17, u + 0.17], [48.42, 48.48], [0.0, 0.05]);
            slab(s, WHITE, f, [u - 0.16, u + 0.16], [49.43, 49.53], [0.1, 0.62]);
        }
    }
    let [x0, z0, x1, z1] = EAVES;
    // Open over the stair, which goes on up into the dome.
    let [a0, b0, a1, b1] = [
        BACK + 0.34,
        MIDDLE - rooms::RIGHT - 0.01,
        FRONT - rooms::ARCH + 0.01,
        MIDDLE - rooms::LEFT + 0.01,
    ];
    for (x, z) in [
        ([x0, x1], [z0, b0]),
        ([x0, x1], [b1, z1]),
        ([x0, a0], [b0, b1]),
        ([a1, x1], [b0, b1]),
    ] {
        cube(s, WHITE, x, [49.53, 49.78], z);
    }
    // The ceiling of the portico.
    let y = 48.12;
    for r in [
        [FRONT, MIDDLE - 10.6, ROW, MIDDLE + 10.6],
        [BACK, MIDDLE - 10.6, FRONT, NORTH],
        [BACK, SOUTH, FRONT, MIDDLE + 10.6],
    ] {
        let corners = rect(r).into_iter().map(|[x, z]| Vec3::new(x, y, z)).collect::<Vec<_>>();
        sheet3(s, C(0xd9dcd2), &corners, Vec3::new(-757.0, -900.0, MIDDLE));
    }
}
