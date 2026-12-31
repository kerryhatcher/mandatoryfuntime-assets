//! The shop fronts, the doors, the marquee and the awnings.

use super::*;

/// How far the marquee, the awnings and the canopy on Third Street reach over the sidewalk.
const MARQUEE: [f32; 4] = [140.6, CHERRY, 145.2, CHERRY + 3.4];
const AWNING: [f32; 2] = [145.5, 155.0];
const CANOPY: [f32; 4] = [THIRD, 109.4, THIRD + 3.0, 118.4];

/// The posts of the canopy.
fn posts() -> [Vec2; 4] {
    [110.0, 112.6, 115.2, 117.8].map(|z| Vec2::new(CANOPY[2] - 0.15, z))
}

pub fn draw(s: &mut Scene) {
    let cherry = Face::new(Vec3::new(WEST, 0.0, CHERRY), Vec3::Z);
    let third = Face::new(Vec3::new(THIRD, 0.0, CHERRY), Vec3::X);
    let long = THIRD - WEST;
    // Each front is a row of piers with a shop window or a door between.
    shops(s, cherry, long, 10, &[3, 6, 8]);
    shops(s, third, CHERRY - ALLEY, 14, &[1, 3, 7, 10, 12]);

    // The dark marquee over the door to the apartments.
    let [x0, z0, x1, z1] = MARQUEE;
    cube(s, FRAME, [x0, x1], [2.75, 3.2], [z0, z1]);
    cube(s, C(0x35504a), [x0 - 0.08, x1 + 0.08], [3.2, 3.32], [z0, z1 + 0.08]);
    cube(
        s,
        M(Mat::SignGlow),
        [x0 + 0.4, x1 - 0.4],
        [2.72, 2.76],
        [z0 + 0.4, z1 - 0.4],
    );
    let front = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z1), Vec3::Z);

    s.letters(
        Mat::Trim,
        "THE DEMPSEY",
        front.p(0.0, 2.975, 0.01),
        front.right,
        front.out,
        0.04,
    );
    // Scallops along its edge, and the chains that hold it.
    for i in 0..11 {
        let u = (i as f32 - 5.0) * 0.41;
        prism(
            s,
            C(0x35504a),
            front,
            &[
                [u - 0.18, 3.32],
                [u + 0.18, 3.32],
                [u + 0.1, 3.52],
                [u, 3.6],
                [u - 0.1, 3.52],
            ],
            [-0.06, 0.04],
        );
    }
    for x in [x0 + 0.3, x1 - 0.3] {
        let (a, b) = (Vec3::new(x, 3.3, z1 - 0.2), Vec3::new(x, 5.7, z0 + 0.1));
        let way = (b - a).normalize();
        s.mat(Mat::Metal)
            .tilted_block((a + b) / 2.0, way, Vec3::X, Vec3::new(a.distance(b), 0.05, 0.05));
    }

    awning(s, cherry, [AWNING[0] - WEST, AWNING[1] - WEST], 2.6, C(0x8a7a5e));
    // The canopy on Third Street stands on posts.
    let [x0, z0, x1, z1] = CANOPY;
    let above = Vec3::new(x0, 60.0, (z0 + z1) / 2.0);
    let red = C(0x7c3328);
    sheet3(
        s,
        red,
        &[
            Vec3::new(x0 + 0.13, 3.35, z0),
            Vec3::new(x0 + 0.13, 3.35, z1),
            Vec3::new(x1, 2.3, z1),
            Vec3::new(x1, 2.3, z0),
        ],
        above,
    );
    cube(s, red, [x1 - 0.04, x1 + 0.02], [1.95, 2.3], [z0, z1]);
    for p in posts() {
        let y = map::ground(p);
        cube(
            s,
            M(Mat::Metal),
            [p.x - 0.05, p.x + 0.05],
            [y - 0.1, 2.3],
            [p.y - 0.05, p.y + 0.05],
        );
    }
}

/// A sloping awning with a straight front edge.
fn awning(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], deep: f32, paint: Ink) {
    let above = f.p((u0 + u1) / 2.0, 60.0, 0.0);
    sheet3(
        s,
        paint,
        &[
            f.p(u0, 3.4, 0.13),
            f.p(u1, 3.4, 0.13),
            f.p(u1, 1.95, deep),
            f.p(u0, 1.95, deep),
        ],
        above,
    );
    slab(s, paint, f, [u0, u1], [1.6, 1.95], [deep - 0.04, deep]);
    for u in [u0, u1] {
        let out = if u == u0 { -f.right } else { f.right };
        for n in [out, -out] {
            tri(s, paint, [f.p(u, 3.4, 0.13), f.p(u, 1.95, deep), f.p(u, 1.95, 0.13)], n);
        }
    }
}

/// `count` openings along a front from its corner at `f`, each between two piers. `doors` says which hold a door.
fn shops(s: &mut Scene, f: Face, long: f32, count: usize, doors: &[usize]) {
    // `u` runs along the front whichever way the face looks.
    let way = if f.out == Vec3::X {
        Vec3::NEG_Z.dot(f.right)
    } else {
        Vec3::X.dot(f.right)
    };
    let span = |a: f32, b: f32| [(a * way).min(b * way), (a * way).max(b * way)];
    let ground = |u: f32| {
        let p = f.p(u * way, 0.0, 0.6);
        map::ground(Vec2::new(p.x, p.z))
    };
    let wide = long / count as f32;
    let head = 2.9;
    slab(s, STONE, f, span(0.02, long - 0.02), [head + 0.35, 3.5], [0.0, 0.16]);
    slab(s, FRAME, f, span(0.02, long - 0.02), [head, head + 0.35], [0.0, 0.08]);
    for i in 0..=count {
        let u = (i as f32 * wide).clamp(0.35, long - 0.35);
        let low = ground(u) - 0.35;
        slab(s, STONE, f, span(u - 0.35, u + 0.35), [low, head + 0.35], [0.0, 0.2]);
        slab(s, CREAM, f, span(u - 0.4, u + 0.4), [low, low + 0.75], [0.0, 0.22]);
    }
    for i in 0..count {
        let (a, b) = (i as f32 * wide + 0.35, (i + 1) as f32 * wide - 0.35);
        let (a, b) = (
            if i == 0 { 0.7 } else { a },
            if i + 1 == count { long - 0.7 } else { b },
        );
        let low = ground((a + b) / 2.0);
        slab(s, FRAME, f, span(a, b), [low - 0.4, head], [0.0, 0.03]);
        slab(s, C(0x4f5a55), f, span(a, b), [low - 0.4, low + 0.5], [0.03, 0.1]);
        panel(
            s,
            M(if i % 3 == 1 { Mat::LitWindow } else { Mat::Glass }),
            f,
            span(a + 0.08, b - 0.08),
            [low + 0.55, head - 0.75],
            0.04,
        );
        panel(
            s,
            M(Mat::Glass),
            f,
            span(a + 0.08, b - 0.08),
            [head - 0.65, head - 0.06],
            0.04,
        );
        for t in [0.25, 0.5, 0.75] {
            let u = a.lerp(b, t);
            slab(s, FRAME, f, span(u - 0.04, u + 0.04), [low + 0.5, head], [0.03, 0.08]);
        }
        slab(s, FRAME, f, span(a, b), [head - 0.75, head - 0.65], [0.03, 0.09]);
        if doors.contains(&i) {
            let u = (a + b) / 2.0;
            slab(
                s,
                STONE,
                f,
                span(u - 1.05, u + 1.05),
                [low - 0.4, low + 2.45],
                [0.03, 0.12],
            );
            for side in [-1.0, 1.0] {
                let c = u + side * 0.44;
                slab(
                    s,
                    C(0x2d2a26),
                    f,
                    span(c - 0.42, c + 0.42),
                    [low + 0.02, low + 2.25],
                    [0.12, 0.15],
                );
                panel(
                    s,
                    M(Mat::LitWindow),
                    f,
                    span(c - 0.28, c + 0.28),
                    [low + 0.7, low + 2.05],
                    0.16,
                );
                let c = u + side * 0.09;
                slab(
                    s,
                    M(Mat::Steel),
                    f,
                    span(c - 0.02, c + 0.02),
                    [low + 0.95, low + 1.3],
                    [0.15, 0.2],
                );
            }
        }
    }
}
