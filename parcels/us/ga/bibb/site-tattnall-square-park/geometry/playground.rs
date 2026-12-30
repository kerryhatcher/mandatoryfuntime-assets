//! The linked play frame south of the courts. See notes/tattnall-square-park.md in the research cache.
//! The aerial gives the slide ends. The heights, stairs and hidden parts of the decks are estimates.

use super::*;

const GREEN: Ink = C(0x224448);
const SAND: Ink = C(0xd6b27c);
const WOOD: Ink = C(0x654932);
const DECKS: [Vec2; 3] = [vec2(-1047.3, 1476.9), vec2(-1044.5, 1476.9), vec2(-1044.5, 1480.2)];
const STAIRS: Vec2 = vec2(-1050.6, 1476.9);

struct Slide {
    start: Vec2,
    end: Vec2,
    lanes: usize,
    paint: Ink,
}

const SLIDES: [Slide; 2] = [
    Slide {
        start: vec2(-1047.3, 1476.0),
        end: vec2(-1047.3, 1474.4),
        lanes: 2,
        paint: SAND,
    },
    Slide {
        start: vec2(-1044.5, 1481.1),
        end: vec2(-1044.7, 1484.4),
        lanes: 3,
        paint: C(0x37706a),
    },
];

impl Slide {
    fn width(&self) -> f32 {
        self.lanes as f32 * 0.64
    }

    fn draw(&self, s: &mut Scene, y: f32) {
        let lip = map::ground(self.end) + 0.22;
        // A shallow lip at both ends and raised dividers between the lanes.
        let point = |t, drop| {
            let p = self.start.lerp(self.end, t);
            Vec3::new(p.x, y + (lip - y) * drop, p.y)
        };
        let run = [
            point(0.0, 0.0),
            point(0.16, 0.06),
            point(0.72, 0.90),
            point(0.88, 0.99),
            point(1.0, 1.0),
        ];
        ink(s, self.paint, |batch| {
            for pair in run.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let side = (b - a).cross(Vec3::Y).normalize();
                beam(batch, a, b, 0.075, self.width());
                for i in 0..=self.lanes {
                    let offset = side * (0.64 * i as f32 - self.width() / 2.0) + Vec3::Y * 0.09;
                    beam(batch, a + offset, b + offset, 0.21, 0.07);
                }
            }
        });
    }
}

fn beam(batch: &mut Batch, a: Vec3, b: Vec3, high: f32, wide: f32) {
    let along = (b - a).normalize();
    let side = along.cross(Vec3::Y).normalize();
    batch.tilted_block(
        (a + b) * 0.5,
        along,
        side.cross(along),
        Vec3::new(a.distance(b) + 0.01, high, wide),
    );
}

fn guard(s: &mut Scene, a: Vec3, b: Vec3) {
    ink(s, SAND, |batch| {
        beam(batch, a + Vec3::Y * 0.86, b + Vec3::Y * 0.86, 0.06, 0.06);
        let count = (a.distance(b) / 0.18).ceil() as usize;
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            batch.block(p + Vec3::Y * 0.41, Vec3::X, Vec3::new(0.034, 0.87, 0.034));
        }
    });
}

pub(super) fn draw(s: &mut Scene) {
    let y = map::ground(DECKS[0]) + 1.2;
    let top = |p: Vec2| Vec3::new(p.x, y, p.y);
    for (n, p) in DECKS.into_iter().enumerate() {
        ink(s, WOOD, |b| {
            b.block(top(p) - Vec3::Y * 0.06, Vec3::X, Vec3::new(1.8, 0.12, 1.8))
        });
        for dx in [-0.86, 0.86] {
            for dz in [-0.86, 0.86] {
                let post = p + vec2(dx, dz);
                let high = if n == 2 { y + 0.95 } else { y + 1.86 };
                lathe(
                    s,
                    GREEN,
                    post.into(),
                    &[(map::ground(post) - 0.15, 0.066), (high, 0.066)],
                    8,
                    0.0,
                );
            }
        }
        if n < 2 {
            // Barrel roofs, open at both ends.
            let arch = |i: usize| {
                let angle = std::f32::consts::PI * i as f32 / 10.0;
                top(p) + Vec3::new(angle.cos(), 1.78 + angle.sin() * 0.55, 0.0)
            };
            ink(s, GREEN, |b| {
                for i in 0..10 {
                    let (a, c) = (arch(i), arch(i + 1));
                    let along = (c - a).normalize();
                    b.tilted_block(
                        (a + c) / 2.0,
                        along,
                        along.cross(Vec3::Z),
                        Vec3::new(a.distance(c) + 0.015, 0.09, 2.04),
                    );
                }
            });
        }
    }
    let [a, b, c] = DECKS.map(top);
    for (start, end) in [(a, b), (b, c)] {
        let way = (end - start).normalize();
        let side = way.cross(Vec3::Y);
        ink(s, WOOD, |batch| {
            beam(
                batch,
                start + way * 0.89 - Vec3::Y * 0.07,
                end - way * 0.89 - Vec3::Y * 0.07,
                0.12,
                1.24,
            )
        });
        for offset in [-0.61, 0.61] {
            guard(s, start + way * 0.89 + side * offset, end - way * 0.89 + side * offset);
        }
    }
    for (p, side) in [(a, Vec3::Z), (b, -Vec3::Z), (b, Vec3::X), (c, Vec3::X), (c, -Vec3::X)] {
        let edge = p + side * 0.87;
        let span = side.cross(Vec3::Y) * 0.86;
        guard(s, edge - span, edge + span);
    }
    // Frog face over the twin slide, and the pale scalloped crest above the wide slide.
    for side in [-1.0, 1.0] {
        let eye = a + Vec3::new(0.48 * side, 2.38, -0.58);
        ink(s, GREEN, |batch| batch.tuft(eye, Vec3::splat(0.28)));
        ink(s, C(0xe1d5ae), |batch| {
            batch.tuft(eye - Vec3::Z * 0.18, Vec3::splat(0.15))
        });
        ink(s, C(0x16232a), |batch| {
            batch.tuft(eye - Vec3::Z * 0.29, Vec3::splat(0.085))
        });
    }
    ink(s, C(0xede1c9), |batch| {
        for i in -1..=1 {
            batch.tuft(
                c + Vec3::new(i as f32 * 0.57, if i == 0 { 1.79 } else { 1.65 }, 0.8),
                Vec3::new(0.5, 0.33, 0.18),
            );
        }
    });
    for dx in [-0.85, 0.85] {
        lathe(
            s,
            GREEN,
            (DECKS[2] + vec2(dx, 0.8)).into(),
            &[(y, 0.045), (y + 1.62, 0.045)],
            8,
            0.0,
        );
    }
    let foot = up(STAIRS, 0.15);
    let landing = a - Vec3::X * 0.9;
    for i in 0..7 {
        let step = foot.lerp(landing, i as f32 / 7.0);
        ink(s, WOOD, |batch| {
            batch.block(step + Vec3::X * 0.17, Vec3::X, Vec3::new(0.35, 0.10, 1.23))
        });
    }
    for z in [-0.58, 0.58] {
        let side = Vec3::Z * z;
        guard(s, foot + side, landing + side);
        ink(s, GREEN, |batch| {
            beam(
                batch,
                foot + side - Vec3::Y * 0.11,
                landing + side - Vec3::Y * 0.11,
                0.18,
                0.08,
            )
        });
    }
    for slide in SLIDES {
        slide.draw(s, y);
    }
}
