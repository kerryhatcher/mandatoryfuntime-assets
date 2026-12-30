//! The two footbridges: red-brown beams, blue rails and posts, and yellow balusters.

use super::*;

/// The two ends of each, on the banks.
pub const BRIDGES: [[Vec2; 2]; 2] = [
    [vec2(-1295.6, 987.0), vec2(-1284.4, 992.1)],
    [vec2(-1323.7, 1026.2), vec2(-1314.8, 1033.3)],
];
const HALF: f32 = 0.85;
const PARTS: usize = 6;
const RAIL: f32 = 1.05;

/// A place on the deck, and its height, which rises a little in the middle.
pub fn deck([a, b]: [Vec2; 2], t: f32) -> (Vec2, f32) {
    let ends = map::ground(a) * (1.0 - t) + map::ground(b) * t;
    (a.lerp(b, t), ends + 0.03 + 1.6 * t * (1.0 - t))
}

fn parts(bridge: [Vec2; 2]) -> impl Iterator<Item = [(Vec2, f32); 2]> {
    (0..PARTS).map(move |i| {
        [
            deck(bridge, i as f32 / PARTS as f32),
            deck(bridge, (i + 1) as f32 / PARTS as f32),
        ]
    })
}

pub fn build(m: &mut Model) {
    for bridge in BRIDGES {
        for [(a, y0), (b, y1)] in parts(bridge) {
            m.ramp(a, b, HALF * 2.0, y0, y1, 0.12, Mat::Pine, Mat::Bark);
        }
    }
}

pub fn draw(s: &mut Scene) {
    for bridge in BRIDGES {
        let along = (bridge[1] - bridge[0]).normalize();
        let level = Vec3::new(along.x, 0.0, along.y);
        for side in [-HALF, HALF] {
            let aside = along.perp() * side;
            let place = |(p, y): (Vec2, f32), above: f32| Vec3::new(p.x + aside.x, y + above, p.y + aside.y);
            let beam = |s: &mut Scene, rgb: u32, [from, to]: [Vec3; 2], high: f32, thick: f32| {
                let way = (to - from).normalize();
                s.tinted(rgb, |batch| {
                    batch.tilted_block(
                        (from + to) / 2.0,
                        way,
                        (Vec3::Y - way * way.y).normalize(),
                        Vec3::new(from.distance(to) + 0.01, high, thick),
                    )
                });
            };
            for [a, b] in parts(bridge) {
                beam(s, 0x7a4436, [place(a, -0.16), place(b, -0.16)], 0.3, 0.12);
                beam(s, 0x2f5f9e, [place(a, RAIL), place(b, RAIL)], 0.07, 0.1);
                beam(s, 0x2f5f9e, [place(a, 0.14), place(b, 0.14)], 0.05, 0.06);
                for (p, y) in [a, b] {
                    s.tinted(0x2f5f9e, |batch| {
                        batch.block(place((p, y), 0.5), level, Vec3::new(0.09, 1.22, 0.09))
                    });
                }
                for k in 1..9 {
                    let t = k as f32 / 9.0;
                    let p = (a.0.lerp(b.0, t), a.1 + (b.1 - a.1) * t);
                    s.tinted(0xe2b92e, |batch| {
                        batch.block(place(p, 0.59), level, Vec3::new(0.035, 0.88, 0.035))
                    });
                }
            }
        }
    }
}
