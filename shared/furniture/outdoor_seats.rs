//! Additional bench variants used by the exterior exporter.
use super::{
    graves::beam,
    shapes::{Face, Ink::C, slab},
};
use crate::{city::Scene, map};
use glam::{Vec2, vec3};

/// A bench of cobblestones under a slab.
pub fn cobble_bench(s: &mut Scene, at: Vec2, look: Vec2) {
    s.place("cobble-bench", "furniture/benches/cobble", |s| {
        let y = map::ground(at);
        let f = Face::new(vec3(at.x, y, at.y), vec3(look.x, 0.0, look.y));
        for u in [-0.52, 0.52] {
            slab(s, C(0x77716a), f, [u - 0.16, u + 0.16], [-0.25, 0.38], [-0.17, 0.17]);
            for i in 0..3 {
                let v = 0.02 + 0.125 * i as f32;
                for (w, d) in [(-0.075, 0.0), (0.075, 0.01)] {
                    slab(
                        s,
                        [C(0x8d877d), C(0x68625c), C(0x9a9388)][(i + usize::from(w > 0.0)) % 3],
                        f,
                        [u + w - 0.065, u + w + 0.065],
                        [v, v + 0.105],
                        [-0.19 - d, 0.19 + d],
                    );
                }
            }
        }
        slab(s, C(0xa9a59a), f, [-0.75, 0.75], [0.38, 0.46], [-0.22, 0.22]);
    });
}

/// Half of a log on four legs, to sit on.
pub fn log_bench(s: &mut Scene, at: Vec2, along: Vec2, y: f32, long: f32) {
    s.place("log-bench", "furniture/benches/log", |s| {
        let (d, side) = (along.normalize() * long / 2.0, along.normalize().perp());
        let p = |t: f32, w: f32, h: f32| {
            let q = at + d * t + side * w;
            vec3(q.x, y + h, q.y)
        };
        beam(s, C(0x8a6a4a), p(-1.0, 0.0, 0.38), p(1.0, 0.0, 0.38), [0.3, 0.13]);
        beam(s, C(0x6f5138), p(-1.0, 0.0, 0.29), p(1.0, 0.0, 0.29), [0.2, 0.08]);
        for t in [-0.75, 0.75] {
            for w in [-1.0, 1.0] {
                beam(
                    s,
                    C(0x6f5138),
                    p(t * 1.1, w * 0.19, 0.0),
                    p(t, w * 0.08, 0.28),
                    [0.06, 0.06],
                );
            }
        }
    });
}
