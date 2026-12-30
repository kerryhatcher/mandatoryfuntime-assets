//! The six columns and the deep beam they carry, the ceiling, the porch down the east side, and the lions.

use super::*;

const TOP: f32 = 43.1;
/// The posts of the side porch.
const SIDE: f32 = -9.45;
const POSTS: [f32; 5] = [5.95, 8.85, 11.75, 14.65, 17.55];

fn columns() -> [[f32; 2]; 6] {
    [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5].map(|i: f32| [MIDDLE + i * 2.38, ROW])
}

fn column(s: &mut Scene, [u, v]: [f32; 2]) {
    let spot = at(u, v).to_array();
    cuboid(
        s,
        TERRA,
        [u - 0.42, u + 0.42],
        [FLOOR, FLOOR + 0.08],
        [v - 0.42, v + 0.42],
    );
    lathe(
        s,
        WHITE,
        spot,
        &[
            (FLOOR + 0.08, 0.4),
            (FLOOR + 0.18, 0.41),
            (FLOOR + 0.25, 0.36),
            (FLOOR + 0.3, 0.35),
            (FLOOR + 0.38, 0.32),
        ],
        20,
        0.0,
    );
    lathe(s, TERRA, spot, &[(FLOOR + 0.38, 0.3), (FLOOR + 1.45, 0.295)], 20, 0.0);
    lathe(
        s,
        DARK,
        spot,
        &[
            (FLOOR + 1.45, 0.33),
            (FLOOR + 1.5, 0.34),
            (FLOOR + 1.52, 0.31),
            (FLOOR + 1.62, 0.31),
        ],
        20,
        0.0,
    );
    // A ring of beads.
    for i in 0..18 {
        let a = std::f32::consts::TAU * i as f32 / 18.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        block(
            s,
            TERRA,
            Vec3::new(spot[0], FLOOR + 1.57, spot[1]) + out * 0.31,
            out,
            Vec3::new(0.05, 0.07, 0.06),
        );
    }
    lathe(
        s,
        BRICK,
        spot,
        &[(FLOOR + 1.62, 0.29), (40.0, 0.28), (TOP - 0.48, 0.245)],
        20,
        0.0,
    );
    // Every other course of the bricks is a little darker.
    for i in 0..15 {
        let y = FLOOR + 1.8 + i as f32 * 0.26;
        let r = 0.293 - (y - FLOOR - 1.6) * 0.0112;
        lathe(s, C(0x86684f), spot, &[(y, r), (y + 0.09, r)], 20, 0.0);
    }
    lathe(
        s,
        TERRA,
        spot,
        &[
            (TOP - 0.48, 0.28),
            (TOP - 0.43, 0.28),
            (TOP - 0.42, 0.24),
            (TOP - 0.3, 0.31),
            (TOP - 0.28, 0.25),
            (TOP - 0.14, 0.36),
            (TOP - 0.08, 0.36),
        ],
        10,
        0.0,
    );
    for (a, b) in [(-1.0_f32, -1.0_f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        cuboid(
            s,
            DARK,
            [u + a * 0.27 - 0.06, u + a * 0.27 + 0.06],
            [TOP - 0.22, TOP - 0.08],
            [v + b * 0.27 - 0.06, v + b * 0.27 + 0.06],
        );
    }
    cuboid(s, TERRA, [u - 0.36, u + 0.36], [TOP - 0.08, TOP], [v - 0.36, v + 0.36]);
}

/// Dentils, blocks under the cornice, and garlands, along the front of the beam.
fn frieze(s: &mut Scene, f: Face, [a, b]: [f32; 2], swags: usize) {
    slab(s, PALE, f, [a, b], [TOP + 0.3, TOP + 0.36], [0.0, 0.05]);
    slab(s, CREAM, f, [a, b], [TOP + 0.8, TOP + 0.86], [0.0, 0.07]);
    let count = ((b - a) / 0.14) as usize;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * (b - a) / count as f32;
        slab(s, CREAM, f, [u - 0.04, u + 0.04], [TOP + 0.86, TOP + 0.95], [0.0, 0.09]);
    }
    let count = ((b - a) / 0.42) as usize;
    for i in 0..=count {
        let u = a + 0.06 + i as f32 * (b - a - 0.12) / count as f32;
        slab(s, CREAM, f, [u - 0.07, u + 0.07], [TOP + 0.97, TOP + 1.06], [0.0, 0.34]);
    }
    let wide = (b - a - 0.6) / swags as f32;
    for i in 0..swags {
        let start = a + 0.3 + i as f32 * wide;
        let point = |t: f32| [start + wide * t, TOP + 0.7 - 0.9 * t * (1.0 - t)];
        for k in 0..6 {
            bar(
                s,
                PALE,
                f,
                point(k as f32 / 6.0),
                point((k + 1) as f32 / 6.0),
                0.07,
                [0.0, 0.04],
            );
        }
        disc(s, PALE, f, [start + wide / 2.0, TOP + 0.66], 0.07, 0.03);
        disc(s, PALE, f, point(0.0), 0.08, 0.045);
    }
}

pub fn draw(s: &mut Scene) {
    for p in columns() {
        column(s, p);
    }
    // The beam, on three sides, and its cornice.
    let (a, b) = (MIDDLE - 6.25, MIDDLE + 6.25);
    cuboid(s, CREAM, [a, b], [TOP, TOP + 1.0], [ROW - 0.3, ROW + 0.3]);
    for u in [[a, a + 0.6], [b - 0.6, b]] {
        cuboid(s, CREAM, u, [TOP, TOP + 1.0], [ROW + 0.3, FRONT]);
    }
    frieze(s, facing(ROW - 0.3), [a, b], 9);
    frieze(s, left(a), [-FRONT, 0.3 - ROW], 2);
    frieze(s, right(b), [ROW - 0.3, FRONT], 2);
    // The ceiling is in deep squares with a net of thin bars.
    let under = [
        p3(a + 0.6, TOP + 0.4, ROW + 0.3),
        p3(b - 0.6, TOP + 0.4, ROW + 0.3),
        p3(b - 0.6, TOP + 0.4, FRONT),
        p3(a + 0.6, TOP + 0.4, FRONT),
    ];
    sheet3(s, C(0x8f8a7c), &under, p3(0.0, -900.0, 4.0));
    for [u, _] in &columns()[1..5] {
        cuboid(
            s,
            CREAM,
            [u - 0.14, u + 0.14],
            [TOP + 0.12, TOP + 0.4],
            [ROW + 0.3, FRONT],
        );
    }
    for i in 0..5 {
        let u = MIDDLE + (i as f32 - 2.0) * 2.38;
        for k in 0..4 {
            let v = ROW + 0.55 + k as f32 * 0.55;
            for way in [-1.0_f32, 1.0] {
                let (from, to) = (
                    p3(u - way * 1.0, TOP + 0.385, v - 0.2),
                    p3(u + way * 1.0, TOP + 0.385, v + 0.2),
                );
                block(
                    s,
                    CREAM,
                    (from + to) / 2.0,
                    (to - from).normalize(),
                    Vec3::new(from.distance(to), 0.02, 0.04),
                );
            }
        }
    }
    side(s);
    for u in [MIDDLE - 4.05, MIDDLE + 4.05] {
        lion(s, u);
    }
}

/// The low porch on the east: square posts of terracotta under a red roof.
fn side(s: &mut Scene) {
    let (low, high) = (40.0, 40.42);
    for v in POSTS {
        let paint =
            |s: &mut Scene, r: f32, y: [f32; 2], paint: Ink| cuboid(s, paint, [SIDE - r, SIDE + r], y, [v - r, v + r]);
        paint(s, 0.22, [FLOOR, FLOOR + 0.16], TERRA);
        paint(s, 0.18, [FLOOR + 0.16, FLOOR + 1.35], BRICK);
        paint(s, 0.15, [FLOOR + 1.35, low - 0.3], TERRA);
        paint(s, 0.18, [low - 0.3, low - 0.08], DARK);
        paint(s, 0.22, [low - 0.08, low], TERRA);
    }
    cuboid(s, TERRA, [SIDE - 0.18, SIDE + 0.18], [low, high], [5.7, BACK - 0.1]);
    cuboid(s, TERRA, [SIDE + 0.18, MIDDLE - HALF], [low, high], [5.7, 6.06]);
    cuboid(s, CREAM, [SIDE - 0.45, SIDE + 0.1], [high, high + 0.12], [5.4, BACK]);
    cuboid(s, CREAM, [SIDE + 0.1, MIDDLE - HALF], [high, high + 0.12], [5.4, 5.8]);
    let paint = C(0xb0aa99);
    sheet3(
        s,
        paint,
        &[
            p3(SIDE, 40.2, 5.9),
            p3(MIDDLE - HALF, 40.2, 5.9),
            p3(MIDDLE - HALF, 40.2, TURN),
            p3(SIDE, 40.2, TURN),
        ],
        p3(-7.0, -900.0, 8.0),
    );
    sheet3(
        s,
        paint,
        &[
            p3(SIDE, 40.2, TURN),
            p3(EAST, 40.2, TURN),
            p3(EAST, 40.2, BACK),
            p3(SIDE, 40.2, BACK),
        ],
        p3(-7.0, -900.0, 14.0),
    );
    let (y, up) = (high + 0.13, 41.05);
    let out = SIDE - 0.45;
    let above = p3(-7.0, 900.0, 10.0);
    sheet3(
        s,
        RED,
        &[
            p3(out, y, 5.4),
            p3(MIDDLE - HALF, y, 5.4),
            p3(MIDDLE - HALF, up, 7.4),
            p3(-7.7, up, 7.4),
        ],
        above,
    );
    sheet3(
        s,
        RED,
        &[p3(out, y, 5.4), p3(-7.7, up, 7.4), p3(-7.7, up, BACK), p3(out, y, BACK)],
        above,
    );
    sheet3(
        s,
        RED,
        &[
            p3(-7.7, up, 7.4),
            p3(MIDDLE - HALF, up, 7.4),
            p3(MIDDLE - HALF, up, TURN),
            p3(-7.7, up, TURN),
        ],
        above,
    );
    // The end that shows at the back.
    sheet3(
        s,
        CREAM,
        &[
            p3(out, y, BACK - 0.01),
            p3(EAST, y, BACK - 0.01),
            p3(EAST, up - 0.05, BACK - 0.01),
        ],
        p3(-9.0, 40.6, 900.0),
    );
}

/// A sitting lion, very plain, that looks at the street.
fn lion(s: &mut Scene, u: f32) {
    // A pot of flowers behind it, as in 2026.
    let at = at(u, 1.85);
    lathe(
        s,
        C(0x3f4a3a),
        [at.x, at.y],
        &[(FLOOR, 0.15), (FLOOR + 0.3, 0.2)],
        10,
        0.0,
    );
    ink(s, C(0x9a5a3a), |b| {
        b.tuft(Vec3::new(at.x, FLOOR + 0.42, at.y), Vec3::new(0.3, 0.22, 0.3))
    });
    let y = 36.45;
    cuboid(s, WHITE, [u - 0.2, u + 0.2], [y, y + 0.08], [0.42, 1.05]);
    let mut lump = |du: f32, dy: f32, v: f32, r: [f32; 3]| {
        ink(s, WHITE, |b| b.tuft(p3(u + du, y + dy, v), Vec3::from(r)));
    };
    lump(0.0, 0.25, 0.85, [0.17, 0.19, 0.2]);
    lump(0.0, 0.42, 0.7, [0.14, 0.26, 0.15]);
    lump(0.0, 0.7, 0.6, [0.17, 0.18, 0.15]);
    lump(0.0, 0.7, 0.47, [0.08, 0.08, 0.09]);
    for du in [-0.09, 0.09] {
        lump(du, 0.2, 0.55, [0.045, 0.16, 0.05]);
        lump(du, 0.12, 0.48, [0.05, 0.04, 0.08]);
    }
}
