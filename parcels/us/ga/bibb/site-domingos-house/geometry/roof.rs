//! The roofs of pale metal with standing seams, and four tall chimneys.

use super::*;

/// The flat top of the main roof.
const TOP: [f32; 4] = [-3.5, 7.2, 2.1, 12.8];

/// A slope from the eaves `a` to `b` up to the edge `d` to `c`, with a seam every so often.
fn slope(s: &mut Scene, [a, b, c, d]: [Vec3; 4]) {
    let hub = (a + b + c + d) / 4.0;
    sheet3(s, TIN, &[a, b, c, d], hub + Vec3::Y * 500.0);
    let long = a.distance(b);
    let along = (b - a) / long;
    let (first, last) = ((d - a).dot(along), (c - a).dot(along));
    let rise = d - a - along * first;
    let count = (long / 0.6) as usize;
    for i in 1..count {
        let x = long * i as f32 / count as f32;
        let mut part = 1.0_f32;
        if first > 0.01 {
            part = part.min(x / first);
        }
        if last < long - 0.01 {
            part = part.min((long - x) / (long - last));
        }
        let from = a + along * x;
        let way = rise.normalize();
        ink(s, C(0xb5b1a5), |batch| {
            batch.tilted_block(
                from + rise * part / 2.0,
                way,
                along.cross(way) * along.cross(way).y.signum(),
                Vec3::new(rise.length() * part, 0.05, 0.03),
            )
        });
    }
}

pub fn draw(s: &mut Scene) {
    let [u0, v0, u1, v1] = [-9.35, 1.73, 7.95, 18.5];
    let (low, high) = (EAVES + 0.01, 50.45);
    let ring = |y: f32, [u0, v0, u1, v1]: [f32; 4]| [p3(u0, y, v0), p3(u1, y, v0), p3(u1, y, v1), p3(u0, y, v1)];
    let (a, b) = (ring(low, [u0, v0, u1, v1]), ring(high, TOP));
    for i in 0..4 {
        let j = (i + 1) % 4;
        slope(s, [a[i], a[j], b[j], b[i]]);
    }
    sheet3(s, C(0xc4bcad), &b, p3(MIDDLE, 900.0, 10.0));
    cuboid(s, TIN, [-1.9, 0.1], [high, high + 0.25], [8.4, 10.2]);
    // The low wings: one long slope across the back, and a ridge along the wing at the left.
    let eave = 43.72;
    cuboid(s, WHITE, [-4.7, 6.8], [eave - 0.16, eave - 0.01], [24.2, 24.5]);
    slope(
        s,
        [
            p3(7.0, eave, 24.5),
            p3(-4.8, eave, 24.5),
            p3(-4.8, 44.55, 17.75),
            p3(7.0, 44.55, 17.75),
        ],
    );
    cuboid(s, WHITE, [6.8, 12.3], [eave - 0.14, eave + 0.01], [16.9, 23.2]);
    slope(
        s,
        [
            p3(12.3, eave + 0.02, 23.2),
            p3(7.0, eave + 0.02, 23.2),
            p3(7.0, 44.3, 16.9),
            p3(12.3, 44.3, 16.9),
        ],
    );
    for (paint, corners, way) in [
        (
            WHITE,
            [p3(12.0, 43.6, 22.9), p3(12.0, 43.6, 17.2), p3(12.0, 44.25, 17.2)],
            FRAME.u,
        ),
        (
            WHITE,
            [p3(6.95, 43.6, 24.2), p3(6.95, 43.6, 17.75), p3(6.95, 44.5, 17.75)],
            FRAME.u,
        ),
    ] {
        sheet3(s, paint, &corners, corners[0] + level(way) * 500.0);
    }
    let high_end = [
        p3(6.8, 43.8, 16.9),
        p3(12.3, 43.8, 16.9),
        p3(12.3, 44.3, 16.9),
        p3(6.8, 44.3, 16.9),
    ];
    sheet3(s, WHITE, &high_end, p3(9.0, 44.0, -900.0));
    let [u0, v0, u1, v1] = LONG;
    let (ridge, top) = (-8.6, 45.0);
    slope(
        s,
        [
            p3(u0 - 0.35, 43.8, v0 - 0.3),
            p3(u0 - 0.35, 43.8, v1 + 0.3),
            p3(ridge, top, v1 + 0.3),
            p3(ridge, top, v0 - 0.3),
        ],
    );
    slope(
        s,
        [
            p3(u1 + 0.35, 43.8, v1 + 0.3),
            p3(u1 + 0.35, 43.8, v0 + 0.5),
            p3(ridge, top, v0 + 0.5),
            p3(ridge, top, v1 + 0.3),
        ],
    );
    let gable = [[-u1, 43.7], [-u0, 43.7], [-ridge, top - 0.03]];
    poly(s, WHITE, behind(v1), &gable, 0.0);
    poly(
        s,
        WHITE,
        facing(v0),
        &gable.map(|[u, y]| [-u, y]).iter().rev().copied().collect::<Vec<_>>(),
        0.0,
    );
    for v in [v0 - 0.3, v1 + 0.3] {
        for u in [u0 - 0.35, u1 + 0.35] {
            // A board under the edge of the roof at each end.
            let f = if v > 20.0 { behind(v) } else { facing(v) };
            let way = if v > 20.0 { -1.0 } else { 1.0 };
            bar(
                s,
                WHITE,
                f,
                [way * u, 43.72],
                [way * ridge, top - 0.09],
                0.16,
                [-0.04, 0.02],
            );
        }
    }
    for (u, v) in [(6.6, 7.9), (6.6, 14.2), (-8.0, 7.9), (-8.0, 14.2)] {
        chimney(s, u, v);
    }
}

/// Painted brick, with a waist and a wider head.
fn chimney(s: &mut Scene, u: f32, v: f32) {
    let paint = C(0xd9cfa8);
    for (r, y) in [
        ([0.32, 0.5], [47.9, 49.9]),
        ([0.38, 0.56], [49.9, 50.05]),
        ([0.28, 0.46], [50.05, 50.9]),
        ([0.33, 0.51], [50.9, 51.05]),
        ([0.38, 0.56], [51.05, 51.6]),
        ([0.31, 0.49], [51.6, 51.72]),
    ] {
        cuboid(s, paint, [u - r[0], u + r[0]], y, [v - r[1], v + r[1]]);
    }
    cuboid(
        s,
        C(0x6b5f58),
        [u - 0.22, u + 0.22],
        [51.72, 51.85],
        [v - 0.38, v + 0.38],
    );
}
