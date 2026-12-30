//! The fluted columns, the band of wreaths they carry, the urns, the lamps, and the hedges of the terrace.

use super::*;

pub const URNS: [f32; 2] = [MIDDLE - 1.8, MIDDLE + 1.8];
const ROW: f32 = 2.8;
/// The faces of the band over the columns, which goes on round the house.
const BAND: [f32; 4] = [-8.72, 2.36, 7.32, 17.87];
const LAMPS: [[f32; 2]; 2] = [[MIDDLE - 1.6, -6.6], [MIDDLE + 1.6, -6.6]];
/// Hedges along the edge of the terrace: `[u0, u1]`, `v`, how high, and the colour.
const HEDGES: [([f32; 2], f32, f32, Ink); 2] = [
    ([-11.5, -2.4], -7.3, 0.6, C(0x55402f)),
    ([1.4, 12.8], -7.9, 0.95, C(0x5e2f3c)),
];

fn columns() -> [f32; 6] {
    [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5].map(|i: f32| MIDDLE + i * 3.02)
}

/// A Doric column: twenty hollow flutes, no foot, and a round cushion under a square slab.
fn column(s: &mut Scene, u: f32) {
    const FLUTES: usize = 20;
    let c = p3(u, 0.0, ROW);
    let neck = CAPS - 0.42;
    let point = |i: usize, y: f32| {
        let a = std::f32::consts::TAU * i as f32 / (2 * FLUTES) as f32;
        let r = 0.44 - 0.075 * (y - FLOOR) / (neck - FLOOR) - if i % 2 == 1 { 0.035 } else { 0.0 };
        c + Vec3::new(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..2 * FLUTES {
        let corners = [point(i, FLOOR), point(i + 1, FLOOR), point(i + 1, neck), point(i, neck)];
        let middle = corners.iter().sum::<Vec3>() / 4.0;
        sheet3(
            s,
            if i % 2 == 0 { WHITE } else { SHADE },
            &corners,
            middle + (middle - c).with_y(0.0) * 900.0,
        );
    }
    let spot = [c.x, c.z];
    lathe(
        s,
        WHITE,
        spot,
        &[
            (neck, 0.375),
            (neck + 0.04, 0.385),
            (neck + 0.05, 0.37),
            (neck + 0.12, 0.38),
            (neck + 0.27, 0.51),
            (neck + 0.3, 0.51),
        ],
        24,
        0.0,
    );
    cuboid(
        s,
        WHITE,
        [u - 0.53, u + 0.53],
        [CAPS - 0.12, CAPS],
        [ROW - 0.43, ROW + 0.53],
    );
}

pub fn draw(s: &mut Scene) {
    for u in columns() {
        column(s, u);
    }
    band(s);
    let [u0, v0, u1, v1] = BAND;
    for (f, line, wreaths) in [
        (facing(v0), [u0, u1], 14),
        (right(u1), [v0, v1], 13),
        (left(u0), [-v1, -v0], 13),
        (behind(v1), [-u1, -u0], 0),
    ] {
        frieze(s, f, line, wreaths);
    }
    for u in URNS {
        urn(s, p3(u, FLOOR + 0.03, 1.8), 1.0);
        urn(s, p3(u, 38.95, 0.92), 0.7);
    }
    for [u, v] in LAMPS {
        outdoors::lantern(s, at(u, v));
    }
    for ([u0, u1], v, tall, paint) in HEDGES {
        let count = ((u1 - u0) / 0.55).round() as usize;
        for i in 0..=count {
            let p = at(u0 + (u1 - u0) * i as f32 / count as f32, v + 0.06 * (i % 3) as f32);
            let y = map::ground(p);
            ink(s, paint, |b| {
                b.tuft(
                    Vec3::new(p.x, y + tall * 0.45, p.y),
                    Vec3::new(0.5, tall * (0.56 + 0.04 * (i % 2) as f32), 0.5),
                )
            });
        }
    }
}

/// The band, open over the portico, where a ceiling is set up inside it.
fn band(s: &mut Scene) {
    let [u0, v0, u1, v1] = BAND;
    let deep = 0.88;
    for (u, v) in [
        ([u0, u1], [v0, v0 + deep]),
        ([u0, u0 + deep], [v0 + deep, HOUSE[1] + 0.2]),
        ([u1 - deep, u1], [v0 + deep, HOUSE[1] + 0.2]),
    ] {
        cuboid(s, WHITE, u, [CAPS, 47.75], v);
    }
    cuboid(s, WHITE, [u0, u1], [CAPS, 47.75], [HOUSE[1] + 0.2, v1]);
    let ceiling = [
        p3(u0 + deep, 46.72, v0 + deep),
        p3(u1 - deep, 46.72, v0 + deep),
        p3(u1 - deep, 46.72, HOUSE[1]),
        p3(u0 + deep, 46.72, HOUSE[1]),
    ];
    sheet3(s, SHADE, &ceiling, p3(MIDDLE, -900.0, 4.0));
    for u in &columns()[1..5] {
        cuboid(
            s,
            WHITE,
            [u - 0.32, u + 0.32],
            [CAPS + 0.12, 46.72],
            [v0 + deep, HOUSE[1]],
        );
    }
    for (grow, y) in [(0.12, [47.7, 47.8]), (0.45, [47.8, 47.95]), (0.65, [47.95, EAVES])] {
        cuboid(s, WHITE, [u0 - grow, u1 + grow], y, [v0 - grow, v1 + grow]);
    }
}

/// A fillet, a row of dentils, and wreaths tied with bows.
fn frieze(s: &mut Scene, f: Face, [a, b]: [f32; 2], wreaths: usize) {
    slab(s, WHITE, f, [a, b], [46.92, 46.98], [0.0, 0.05]);
    let count = ((b - a) / 0.14) as usize;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * (b - a) / count as f32;
        slab(s, SHADE, f, [u - 0.04, u + 0.04], [46.84, 46.92], [0.0, 0.045]);
    }
    for i in 0..wreaths {
        let u = a + (i as f32 + 0.5) * (b - a) / wreaths as f32;
        ring(s, SHADE, f, [u, 47.3], 0.15, 0.22, [0.0, 0.035]);
        for way in [-1.0, 1.0] {
            bar(s, SHADE, f, [u, 47.52], [u + way * 0.2, 47.6], 0.05, [0.0, 0.03]);
        }
    }
}

/// A white urn with a plant.
fn urn(s: &mut Scene, p: Vec3, size: f32) {
    let profile = [
        (0.0, 0.2),
        (0.08, 0.2),
        (0.1, 0.12),
        (0.2, 0.08),
        (0.28, 0.1),
        (0.36, 0.25),
        (0.52, 0.31),
        (0.62, 0.27),
        (0.7, 0.34),
        (0.74, 0.34),
    ];
    let profile = profile.map(|(y, r)| (p.y + y * size, r * size));
    lathe(s, WHITE, [p.x, p.z], &profile, 14, 0.0);
    s.mat(Mat::DarkLeaf)
        .tuft(p + Vec3::Y * 0.92 * size, Vec3::new(0.27, 0.3, 0.27) * size);
}
