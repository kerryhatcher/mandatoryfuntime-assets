//! What is in the rooms: cupboards, kitchen and baths, the fireplace, furniture, lamps and plants. Places are pixels of the
//! plan, as in `plan`.

use super::*;

type Box = ([f32; 4], [f32; 2], Ink);

/// Small light pebbles in a bed, so many in a square metre.
pub fn pebbles(s: &mut Scene, [x0, y0, x1, y1]: [f32; 4], y: f32, thick: f32) {
    let ([u0, v0], [u1, v1]) = (on([x0, y0]), on([x1, y1]));
    SITE.level(s, C(0xa28f74), &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y, true);
    let mut dice = Dice((x0 * 3.0 + y0) as u32);
    for _ in 0..((u1 - u0) * (v1 - v0) * thick) as usize {
        let (u, v, r) = (
            u0 + 0.05 + (u1 - u0 - 0.1) * dice.roll(),
            v0 + 0.05 + (v1 - v0 - 0.1) * dice.roll(),
            0.015 + 0.02 * dice.roll(),
        );
        let p = SITE.at(u, v);
        s.tinted([0xb8a27c, 0x92795a, 0xc2ad88][(dice.roll() * 3.0) as usize % 3], |b| {
            b.block(
                Vec3::new(p.x, y + r * 0.4, p.y),
                Vec3::X,
                Vec3::new(r * 2.0, r, r * 1.7),
            )
        });
    }
}
