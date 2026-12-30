//! The front on College Street: the porches, the bay with the church's name, and the tower.

use super::*;

/// A face that looks along `-x`, with its middle at `z`. To its right is `+z`.
fn west(x: f32, z: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, z), Vec3::NEG_X)
}

/// The columns: a pair at each end of each porch, and one more at each back corner.
pub fn columns() -> impl Iterator<Item = Vec2> {
    let x = PORCHES[0][0] + 0.5;
    [-1.0, 1.0].into_iter().flat_map(move |side| {
        [(x, 9.75), (x, 8.8), (x, 4.75), (x, 3.85), (x + 3.2, 9.75)].map(|(x, z)| Vec2::new(x, MIDDLE + side * z))
    })
}

/// A fluted column with an Ionic capital.
fn column(s: &mut Scene, p: Vec2) {
    let (at, r) = ([p.x, p.y], 0.31);
    cube(
        s,
        WHITE,
        [p.x - 0.42, p.x + 0.42],
        [PORCH_FLOOR, PORCH_FLOOR + 0.12],
        [p.y - 0.42, p.y + 0.42],
    );
    let foot = PORCH_FLOOR + 0.12;
    let neck = ARCHITRAVE - 0.5;
    lathe(
        s,
        WHITE,
        at,
        &[
            (foot, 0.41),
            (foot + 0.1, 0.41),
            (foot + 0.16, 0.34),
            (foot + 0.24, 0.37),
            (foot + 0.3, r),
            (neck, r * 0.87),
            (neck + 0.12, r * 1.15),
        ],
        16,
        0.0,
    );
    for i in 0..12 {
        let way = Vec2::from_angle((i as f32 + 0.5) * std::f32::consts::TAU / 12.0);
        let side = Vec3::new(-way.y, 0.0, way.x);
        let (low, high) = (foot + 0.4, neck - 0.1);
        let lean = r * 0.94;
        s.tinted(0xb9b8b2, |b| {
            b.block(
                Vec3::new(p.x + way.x * lean, (low + high) / 2.0, p.y + way.y * lean),
                side,
                Vec3::new(0.055, high - low, 0.035),
            )
        });
    }
    // The scrolls look out on all four sides, as they do at the corners.
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let f = Face::new(Vec3::new(p.x, neck + 0.2, p.y), out);
        for side in [-0.3, 0.3] {
            prism(
                s,
                WHITE,
                f,
                &circle(side, 0.0, 0.16, 0.0, std::f32::consts::TAU, 12),
                [0.2, 0.36],
            );
            disc(s, C(0xb9b8b2), f, [side, 0.0], 0.06, 0.37);
        }
        slab(s, WHITE, f, [-0.3, 0.3], [0.02, 0.14], [0.0, 0.33]);
    }
    cube(
        s,
        WHITE,
        [p.x - 0.42, p.x + 0.42],
        [neck + 0.36, ARCHITRAVE],
        [p.y - 0.42, p.y + 0.42],
    );
}

/// The white band over the columns, with its row of dentils and its cornice, on one face from `a` to `b`.
pub fn entablature(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    slab(s, WHITE, f, [a, b], [ARCHITRAVE, ARCHITRAVE + 0.55], [0.0, 0.08]);
    slab(
        s,
        WHITE,
        f,
        [a - 0.06, b + 0.06],
        [ARCHITRAVE + 0.55, ARCHITRAVE + 0.66],
        [0.0, 0.16],
    );
    slab(s, WHITE, f, [a, b], [ARCHITRAVE + 0.66, CORNICE - 0.55], [0.0, 0.05]);
    let count = ((b - a) / 0.26) as usize;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * (b - a) / count as f32;
        slab(
            s,
            WHITE,
            f,
            [u - 0.07, u + 0.07],
            [CORNICE - 0.55, CORNICE - 0.36],
            [0.0, 0.2],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [a - 0.3, b + 0.3],
        [CORNICE - 0.36, CORNICE - 0.18],
        [0.0, 0.4],
    );
    slab(
        s,
        WHITE,
        f,
        [a - 0.42, b + 0.42],
        [CORNICE - 0.18, CORNICE],
        [0.0, 0.52],
    );
}

/// Two lights of stained glass in a white frame, each with an oval in the middle.
pub fn stained(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2], wide: f32) {
    let h = wide / 2.0;
    slab(s, WHITE, f, [u - h, u + h], [low, high], [0.0, 0.05]);
    for side in [-1.0, 1.0] {
        let (a, b) = (u + side * h / 2.0 - h / 2.0 + 0.08, u + side * h / 2.0 + h / 2.0 - 0.08);
        let (v0, v1) = (low + 0.09, high - 0.09);
        panel(s, C(0xa8813c), f, [a, b], [v0, v1], 0.055);
        panel(s, C(0x66754a), f, [a + 0.06, b - 0.06], [v0 + 0.07, v1 - 0.07], 0.06);
        let (um, vm, tall) = ((a + b) / 2.0, (v0 + v1) / 2.0, (v1 - v0) * 0.27);
        let oval = |k: f32| {
            (0..14)
                .map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 14.0))
                .map(|w| [um + w.x * (b - a) * 0.3 * k, vm + w.y * tall * k])
                .collect::<Vec<_>>()
        };
        poly(s, C(0x7a3f2c), f, &oval(1.15), 0.064);
        poly(s, C(0xd8cfa2), f, &oval(0.95), 0.068);
        slab(
            s,
            C(0x7c5a2a),
            f,
            [um - 0.02, um + 0.02],
            [vm - tall * 0.6, vm + tall * 0.6],
            [0.06, 0.074],
        );
        slab(
            s,
            C(0x7c5a2a),
            f,
            [um - 0.09, um + 0.09],
            [vm + tall * 0.1, vm + tall * 0.1 + 0.04],
            [0.06, 0.073],
        );
        for k in 1..5 {
            let v = v0 + (v1 - v0) * k as f32 / 5.0;
            slab(s, C(0x3a3830), f, [a, b], [v - 0.008, v + 0.008], [0.055, 0.076]);
        }
    }
}

/// A window with a white frame and a middle rail.
pub fn window(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2], wide: f32) {
    let h = wide / 2.0;
    slab(s, WHITE, f, [u - h, u + h], [low, high], [0.0, 0.05]);
    panel(
        s,
        PANE,
        f,
        [u - h + 0.09, u + h - 0.09],
        [low + 0.09, high - 0.09],
        0.06,
    );
    slab(
        s,
        WHITE,
        f,
        [u - h, u + h],
        [(low + high) / 2.0 - 0.04, (low + high) / 2.0 + 0.04],
        [0.05, 0.09],
    );
    slab(s, WHITE, f, [u - h - 0.1, u + h + 0.1], [low - 0.14, low], [0.0, 0.14]);
}

fn porch(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], door: f32) {
    // The roof over it, with the brick wall above.
    cube(s, WHITE, [x0, x1], [ARCHITRAVE, CORNICE], [z0, z1]);
    cube(
        s,
        BRICK_RED,
        [x0 + 0.1, x1],
        [CORNICE, PARAPET - 0.12],
        [z0 + 0.1, z1 - 0.1],
    );
    cube(
        s,
        WHITE,
        [x0 + 0.02, x1],
        [PARAPET - 0.12, PARAPET],
        [z0 + 0.02, z1 - 0.02],
    );
    let middle = (z0 + z1) / 2.0;
    let half = (z1 - z0) / 2.0;
    entablature(s, west(x0, middle), [-half, half]);
    // The doorway, at the back.
    let f = west(x1, door);
    let away = if door < MIDDLE { 1.0 } else { -1.0 };
    let (floor, spring) = (PORCH_FLOOR, PORCH_FLOOR + 2.75);
    for side in [-1.05, 1.05] {
        slab(
            s,
            WHITE,
            f,
            [side - 0.17, side + 0.17],
            [floor, spring - 0.1],
            [0.0, 0.16],
        );
        slab(
            s,
            WHITE,
            f,
            [side - 0.24, side + 0.24],
            [spring - 0.32, spring - 0.1],
            [0.0, 0.22],
        );
    }
    slab(s, WHITE, f, [-1.4, 1.4], [spring - 0.1, spring + 0.22], [0.0, 0.3]);
    // A round light of coloured glass between two scrolls, under the arch.
    let from = spring + 0.22;
    poly(
        s,
        WHITE,
        f,
        &circle(0.0, from, 1.02, 0.0, std::f32::consts::PI, 16),
        0.04,
    );
    band(
        s,
        WHITE,
        f,
        &circle(0.0, from, 1.02, 0.0, std::f32::consts::PI, 16),
        &circle(0.0, from, 1.34, 0.0, std::f32::consts::PI, 16),
        [0.0, 0.2],
    );
    ring(s, WHITE, f, [0.0, from + 0.5], 0.3, 0.42, [0.04, 0.14]);
    disc(s, C(0x5f6a4e), f, [0.0, from + 0.5], 0.3, 0.05);
    disc(s, C(0x9a8a4a), f, [0.0, from + 0.5], 0.12, 0.055);
    for side in [-1.0, 1.0] {
        bar(
            s,
            C(0xcfcec8),
            f,
            [side * 0.36, from + 0.2],
            [side * 0.72, from + 0.42],
            0.1,
            [0.04, 0.1],
        );
        disc(s, C(0xcfcec8), f, [side * 0.74, from + 0.46], 0.11, 0.1);
    }
    // A narrow window beside it, under a stone hood, and another above.
    let u = away * 2.25;
    window(s, f, u, [floor + 0.85, floor + 2.35], 0.62);
    slab(
        s,
        WHITE,
        f,
        [u - 0.5, u + 0.5],
        [floor + 2.45, floor + 2.75],
        [0.0, 0.2],
    );
    window(s, f, u, [floor + 3.7, floor + 4.9], 0.62);
    // The lamp in its ceiling.
    cube(
        s,
        M(Mat::SignGlow),
        [x0 + 1.9, x0 + 2.2],
        [ARCHITRAVE - 0.16, ARCHITRAVE - 0.01],
        [door - 0.15, door + 0.15],
    );
}

/// The white bay between the porches, under a small pediment.
fn bay(s: &mut Scene) {
    let f = west(TOWER[0], MIDDLE);
    slab(s, WHITE, f, [-2.45, 2.45], [27.6, ARCHITRAVE], [0.0, 0.12]);
    slab(s, WHITE, f, [-2.6, 2.6], [26.5, 28.6], [0.0, 0.4]);
    for side in [-1.95, 1.95] {
        slab(
            s,
            WHITE,
            f,
            [side - 0.36, side + 0.36],
            [28.6, ARCHITRAVE - 0.5],
            [0.12, 0.34],
        );
        slab(s, WHITE, f, [side - 0.44, side + 0.44], [28.6, 28.85], [0.12, 0.42]);
        let top = f.moved(side, ARCHITRAVE - 0.3, 0.2);
        for scroll in [-0.34, 0.34] {
            prism(
                s,
                WHITE,
                top,
                &circle(scroll, 0.0, 0.17, 0.0, std::f32::consts::TAU, 12),
                [0.0, 0.28],
            );
            disc(s, C(0xb9b8b2), top, [scroll, 0.0], 0.06, 0.29);
        }
        slab(
            s,
            WHITE,
            f,
            [side - 0.44, side + 0.44],
            [ARCHITRAVE - 0.14, ARCHITRAVE],
            [0.12, 0.44],
        );
    }
    for u in [-0.62, 0.62] {
        stained(s, f.moved(u, 0.0, 0.12), 0.0, [29.0, 31.4], 1.0);
        stained(s, f.moved(u, 0.0, 0.12), 0.0, [33.1, 34.7], 1.0);
    }
    slab(s, WHITE, f, [-1.42, 1.42], [31.62, 32.8], [0.12, 0.2]);
    for (i, line) in ["CENTENARY", "UNITED METHODIST", "CHURCH"].into_iter().enumerate() {
        s.letters(
            Mat::Charcoal,
            line,
            f.p(0.0, 32.52 - i as f32 * 0.31, 0.21),
            f.right,
            f.out,
            0.025,
        );
    }
    let f = f.moved(0.0, 0.0, 0.3);
    slab(s, WHITE, f, [-2.6, 2.6], [ARCHITRAVE, CORNICE], [-0.3, 0.0]);
    entablature(s, f, [-2.6, 2.6]);
    prism(
        s,
        WHITE,
        f,
        &[[-3.0, CORNICE], [3.0, CORNICE], [0.0, CORNICE + 1.55]],
        [-0.3, 0.1],
    );
    poly(
        s,
        C(0xcfcec8),
        f,
        &[[-2.0, CORNICE + 0.18], [2.0, CORNICE + 0.18], [0.0, CORNICE + 1.15]],
        0.11,
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [side * 3.15, CORNICE + 0.02],
            [0.0, CORNICE + 1.68],
            0.22,
            [-0.3, 0.52],
        );
        bar(
            s,
            M(Mat::Shingle),
            f,
            [side * 3.15, CORNICE + 0.16],
            [0.0, CORNICE + 1.83],
            0.06,
            [-0.3, 0.54],
        );
    }
}

fn tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = TOWER;
    let (xm, zm) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let (sill, belfry, head) = (45.4, 46.3, 50.7);
    cube(s, BRICK_RED, [x0, x1], [26.0, sill], [z0, z1]);
    // The bell stage is set back a little.
    cube(s, BRICK_RED, [x0 + 0.2, x1 - 0.2], [sill, head], [z0 + 0.2, z1 - 0.2]);
    let ring = |s: &mut Scene, paint: Ink, out: f32, low: f32, high: f32| {
        cube(s, paint, [x0 - out, x1 + out], [low, high], [z0 - out, z1 + out])
    };
    ring(s, STONE, 0.12, sill, sill + 0.35);
    ring(s, STONE, 0.42, sill + 0.35, sill + 0.55);
    ring(s, STONE, 0.1, sill + 0.55, belfry);
    ring(s, STONE, 0.05, head, head + 0.55);
    ring(s, STONE, 0.62, head + 0.95, TOWER_TOP - 0.12);
    ring(s, C(0x5f7a7a), 0.68, TOWER_TOP - 0.12, TOWER_TOP);
    for (out, half, deep) in [
        (Vec3::NEG_X, (z1 - z0) / 2.0, (x1 - x0) / 2.0),
        (Vec3::X, (z1 - z0) / 2.0, (x1 - x0) / 2.0),
        (Vec3::Z, (x1 - x0) / 2.0, (z1 - z0) / 2.0),
        (Vec3::NEG_Z, (x1 - x0) / 2.0, (z1 - z0) / 2.0),
    ] {
        let f = Face::new(Vec3::new(xm, 0.0, zm) + out * deep, out);
        // A small window under a stone hood with a keystone.
        window(s, f, 0.0, [40.4, 42.7], 0.85);
        slab(s, STONE, f, [-0.85, 0.85], [42.8, 43.25], [0.0, 0.14]);
        for u in [-0.72, 0.72] {
            slab(s, STONE, f, [u - 0.16, u + 0.16], [42.4, 42.8], [0.0, 0.14]);
        }
        slab(s, STONE, f, [-0.18, 0.18], [42.7, 43.45], [0.0, 0.24]);
        for i in 0..9 {
            let u = (i as f32 - 4.0) * (half - 0.2) / 4.0;
            slab(
                s,
                STONE,
                f,
                [u - 0.12, u + 0.12],
                [sill + 0.1, sill + 0.35],
                [0.0, 0.34],
            );
            slab(
                s,
                STONE,
                f,
                [u - 0.15, u + 0.15],
                [head + 0.5, head + 0.95],
                [0.0, 0.55],
            );
        }
        for u in [-half + 0.35, -half + 1.0, half - 1.0, half - 0.35] {
            slab(s, STONE, f, [u - 0.13, u + 0.13], [sill - 0.55, sill], [0.0, 0.2]);
            let g = f.moved(u, 0.0, -0.2);
            slab(s, STONE, g, [-0.24, 0.24], [belfry, head - 0.35], [0.0, 0.2]);
            slab(s, STONE, g, [-0.3, 0.3], [head - 0.35, head], [0.0, 0.3]);
        }
        // The arch, with white louvres in it.
        let g = f.moved(0.0, 0.0, -0.2);
        let (r, spring) = (1.12, 49.0);
        let mut opening = circle(0.0, spring, r, 0.0, std::f32::consts::PI, 18);
        opening.extend([[-r, belfry + 0.02], [r, belfry + 0.02]]);
        poly(s, WHITE, g, &opening, 0.02);
        for i in 0..16 {
            let v = belfry + 0.2 + i as f32 * 0.23;
            let half = if v > spring {
                (r * r - (v - spring) * (v - spring)).max(0.0).sqrt()
            } else {
                r
            } - 0.1;
            if half > 0.1 {
                slab(s, C(0xc2c1bb), g, [-half, half], [v, v + 0.07], [0.02, 0.06]);
            }
        }
        band(
            s,
            STONE,
            g,
            &circle(0.0, spring, r, 0.0, std::f32::consts::PI, 18),
            &circle(0.0, spring, r + 0.24, 0.0, std::f32::consts::PI, 18),
            [0.0, 0.14],
        );
        slab(s, STONE, g, [-0.15, 0.15], [spring + r - 0.05, head], [0.0, 0.22]);
    }
    let edge = [
        [x0 - 0.6, z0 - 0.6],
        [x1 + 0.6, z0 - 0.6],
        [x1 + 0.6, z1 + 0.6],
        [x0 - 0.6, z1 + 0.6],
    ]
    .map(|[x, z]| Vec3::new(x, TOWER_TOP, z));
    for i in 0..4 {
        sheet3(
            s,
            RED_TILE,
            &[edge[i], edge[(i + 1) % 4], Vec3::new(xm, SPIRE, zm)],
            Vec3::new(xm, SPIRE + 40.0, zm),
        );
    }
    lathe(
        s,
        IRON,
        [xm, zm],
        &[
            (SPIRE - 0.1, 0.12),
            (SPIRE + 0.15, 0.16),
            (SPIRE + 0.3, 0.05),
            (SPIRE + 0.6, 0.02),
        ],
        8,
        0.0,
    );
}

pub fn draw(s: &mut Scene) {
    for (porch_at, door) in PORCHES.into_iter().zip(DOORS) {
        porch(s, porch_at, door);
    }
    for p in columns() {
        column(s, p);
    }
    bay(s);
    tower(s);
    // The sign on the lawn, striped like a rainbow.
    let f = west(-988.9, 1555.2);
    for u in [-0.95, 0.95] {
        slab(
            s,
            IRON,
            f,
            [u - 0.03, u + 0.03],
            [map::ground(vec2(-988.9, 1555.2)) - 0.2, 28.75],
            [-0.03, 0.03],
        );
    }
    for (i, rgb) in [0xc8553a, 0xd98a45, 0xe0b85a, 0x6f9a6a, 0x4a6fa8]
        .into_iter()
        .enumerate()
    {
        slab(
            s,
            C(rgb),
            f,
            [-0.92, 0.92],
            [28.45 - i as f32 * 0.17, 28.62 - i as f32 * 0.17],
            [-0.02, 0.02],
        );
    }
    s.letters(
        Mat::Charcoal,
        "ALL MEANS ALL",
        f.p(0.0, 28.28, 0.025),
        f.right,
        f.out,
        0.021,
    );
    for (x, z) in [
        (-987.4, 1554.6),
        (-987.6, 1555.9),
        (-987.4, 1557.5),
        (-987.6, 1559.1),
        (-987.4, 1560.4),
        (-987.4, 1567.4),
        (-987.0, 1568.8),
    ] {
        shrub(s, Vec2::new(x, z), 0.62, Mat::DarkLeaf);
    }
}
