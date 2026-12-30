//! The low hipped roof behind its white gutters, the roofs of the two wings, and four brick chimneys.

use super::*;

const TOP: f32 = 50.8;

pub fn draw(s: &mut Scene) {
    let ring = |y: f32, [u0, v0, u1, v1]: [f32; 4]| [p3(u0, y, v0), p3(u1, y, v0), p3(u1, y, v1), p3(u0, y, v1)];
    let above = Vec3::Y * 900.0;
    let hipped = |s: &mut Scene, paint: Ink, a: [Vec3; 4], b: [Vec3; 4]| {
        for i in 0..4 {
            let j = (i + 1) % 4;
            sheet3(s, paint, &[a[i], a[j], b[j], b[i]], a[i] + above);
        }
    };
    // The gutters go all round, and the part over the right side is flat.
    let tin = C(0xdcdad4);
    let r = CURVE + 0.45;
    let corner: Vec<_> = [HUB]
        .into_iter()
        .chain(curve(r))
        .map(|[u, v]| p3(u, EAVES + 0.01, v))
        .collect();
    let (west, front, behind) = (HOUSE[0] - 0.85, HUB[1] - r, BACK + 0.3);
    for part in [
        ring(EAVES + 0.01, [west, front, HUB[0], behind]).to_vec(),
        corner,
        ring(EAVES + 0.01, [HUB[0], HUB[1], HUB[0] + r, behind]).to_vec(),
    ] {
        sheet3(s, tin, &part, part[0] + above);
    }
    cuboid(s, WHITE, [west, HUB[0] + r], [48.75, EAVES], [BACK + 0.02, behind]);
    let deck = [-3.2, 4.7, 1.6, 8.2];
    hipped(
        s,
        C(0x6d7074),
        ring(EAVES + 0.03, [-8.35, -0.95, 7.75, 14.0]),
        ring(TOP, deck),
    );
    let flat = ring(TOP, deck);
    sheet3(s, tin, &flat, flat[0] + above);
    cuboid(s, C(0x8f5044), [-2.6, -1.4], [TOP, TOP + 0.25], [6.6, 7.6]);
    for [u0, v0, u1, v1] in WINGS {
        cuboid(s, WHITE, [u0 - 0.15, u1 + 0.15], [48.0, 48.2], [v0 + 0.32, v1 + 0.3]);
        let peak = (v0 + v1) / 2.0 + 0.2;
        hipped(
            s,
            tin,
            ring(48.21, [u0 - 0.15, v0 + 0.32, u1 + 0.15, v1 + 0.3]),
            ring(48.6, [u0 + 1.8, peak, u1 - 1.8, peak + 0.02]),
        );
    }
    for u in [HOUSE[0] + 0.55, HOUSE[2] - 0.65] {
        for v in [5.2, 11.2] {
            chimney(s, u, v);
        }
    }
}

fn chimney(s: &mut Scene, u: f32, v: f32) {
    for (r, y) in [
        ([0.36, 0.55], [EAVES, 51.35]),
        ([0.41, 0.6], [51.35, 51.47]),
        ([0.36, 0.55], [51.47, 51.8]),
        ([0.42, 0.61], [51.8, 51.95]),
        ([0.48, 0.67], [51.95, 52.2]),
    ] {
        cuboid(s, BRICK, [u - r[0], u + r[0]], y, [v - r[1], v + r[1]]);
    }
    for way in [-1.0, 1.0] {
        cuboid(
            s,
            C(0x2b2421),
            [u - 0.2, u + 0.2],
            [52.2, 52.22],
            [v + way * 0.28 - 0.18, v + way * 0.28 + 0.18],
        );
    }
}
