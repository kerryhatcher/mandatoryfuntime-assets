//! What the hall is built from: boxes, faces of walls, round columns, sloped tops and strokes of lettering.

use super::*;

/// An upright face of a building, seen from outside. Places along it are x on the north and south faces,
/// and z on the east and west ones.
#[derive(Clone, Copy)]
pub enum Face {
    North(f32),
    South(f32),
    East(f32),
    West(f32),
}

impl Face {
    /// The plan of the point `along` the face, `proud` metres out from it.
    pub fn plan(self, along: f32, proud: f32) -> Vec2 {
        match self {
            Face::North(z) => Vec2::new(along, z - proud),
            Face::South(z) => Vec2::new(along, z + proud),
            Face::East(x) => Vec2::new(x + proud, along),
            Face::West(x) => Vec2::new(x - proud, along),
        }
    }

    pub fn point(self, along: f32, height: f32, proud: f32) -> Vec3 {
        let p = self.plan(along, proud);
        at(p.x, p.y, height)
    }

    pub fn out(self) -> Vec3 {
        match self {
            Face::North(_) => Vec3::NEG_Z,
            Face::South(_) => Vec3::Z,
            Face::East(_) => Vec3::X,
            Face::West(_) => Vec3::NEG_X,
        }
    }

    /// The way to the right, for someone who looks at the face.
    pub fn right(self) -> Vec3 {
        Vec3::Y.cross(self.out())
    }

    /// `along` moved `aside` metres to the viewer's right.
    pub fn aside(self, along: f32, aside: f32) -> f32 {
        let right = self.right();
        along + aside * (right.x + right.z)
    }
}

/// The corners of an outline moved `by` metres outwards. Each corner must be square.
pub fn grow(outline: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let count = outline.len();
    let normal = |a: Vec2, b: Vec2| {
        let way = (b - a).normalize();
        Vec2::new(way.y, -way.x)
    };
    (0..count)
        .map(|i| {
            let [a, b, c] = [outline[(i + count - 1) % count], outline[i], outline[(i + 1) % count]].map(Vec2::from);
            (b + (normal(a, b) + normal(b, c)) * by).into()
        })
        .collect()
}

pub fn rectangle([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

impl Scene {
    /// A box from one x, z and height to another.
    pub(super) fn ch_cuboid(&mut self, rgb: u32, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2], [h0, h1]: [f32; 2]) {
        let middle = at((x0 + x1) / 2.0, (z0 + z1) / 2.0, (h0 + h1) / 2.0);
        self.tinted(rgb, |b| {
            b.block(middle, Vec3::X, Vec3::new((x1 - x0).abs(), h1 - h0, (z1 - z0).abs()))
        });
    }

    /// A box against a face, from `d0` to `d1` out from it.
    pub(super) fn ch_slab(&mut self, rgb: u32, face: Face, [a0, a1]: [f32; 2], [h0, h1]: [f32; 2], [d0, d1]: [f32; 2]) {
        let middle = face.point((a0 + a1) / 2.0, (h0 + h1) / 2.0, (d0 + d1) / 2.0);
        self.tinted(rgb, |b| {
            b.block(middle, face.right(), Vec3::new((a1 - a0).abs(), h1 - h0, d1 - d0))
        });
    }

    /// The sides of an outline between two heights, with a level top if asked, and an underside.
    pub(super) fn ch_prism(&mut self, rgb: u32, outline: &[[f32; 2]], [h0, h1]: [f32; 2], top: bool, under: bool) {
        let base = base();
        self.tinted(rgb, |b| {
            b.walls(outline, base + h0, base + h1);
            if top {
                b.sheet(outline, base + h1, true);
            }
            if under {
                b.sheet(outline, base + h0, false);
            }
        });
    }

    /// A round shaft, narrower or wider at the top, with smooth sides.
    pub(super) fn ch_round(&mut self, rgb: u32, x: f32, z: f32, [h0, h1]: [f32; 2], [r0, r1]: [f32; 2], sides: usize) {
        let middle = at(x, z, 0.0);
        self.tinted(rgb, |b| {
            for i in 0..sides {
                let [u, v] = [i, i + 1].map(|i| {
                    let turn = i as f32 / sides as f32 * std::f32::consts::TAU;
                    Vec3::new(turn.cos(), 0.0, turn.sin())
                });
                let lean = (r0 - r1) / (h1 - h0);
                let corner =
                    |way: Vec3, r: f32, h: f32| (middle + way * r + Vec3::Y * h, (way + Vec3::Y * lean).normalize());
                b.fan([
                    corner(v, r0, h0),
                    corner(u, r0, h0),
                    corner(u, r1, h1),
                    corner(v, r1, h1),
                ]);
                b.triangle(
                    [
                        middle + u * r1 + Vec3::Y * h1,
                        middle + v * r1 + Vec3::Y * h1,
                        middle + Vec3::Y * h1,
                    ],
                    Vec3::Y,
                );
                b.triangle(
                    [
                        middle + u * r0 + Vec3::Y * h0,
                        middle + v * r0 + Vec3::Y * h0,
                        middle + Vec3::Y * h0,
                    ],
                    Vec3::NEG_Y,
                );
            }
        });
    }

    /// A solid with four upright sides and a top that need not be level. The corners go round the plan.
    pub(super) fn ch_wedge(&mut self, rgb: u32, plan: [Vec2; 4], foot: f32, tops: [f32; 4]) {
        let low = plan.map(|p| at(p.x, p.y, foot));
        let high: [Vec3; 4] = std::array::from_fn(|i| at(plan[i].x, plan[i].y, tops[i]));
        let middle = low.iter().sum::<Vec3>() / 4.0;
        self.tinted(rgb, |b| {
            for i in 0..4 {
                let j = (i + 1) % 4;
                let side = (low[j] - low[i]).cross(Vec3::Y).normalize_or_zero();
                let out = if side.dot((low[i] + low[j]) / 2.0 - middle) < 0.0 {
                    -side
                } else {
                    side
                };
                b.quad([low[i], low[j], high[j], high[i]], out);
            }
            let up = (high[2] - high[0]).cross(high[3] - high[1]).normalize_or(Vec3::Y);
            b.quad(high, if up.y < 0.0 { -up } else { up });
        });
    }

    /// A straight bar from one point to another.
    pub(super) fn ch_bar(&mut self, rgb: u32, from: Vec3, to: Vec3, thick: f32) {
        let along = (to - from).normalize_or(Vec3::X);
        let up = if along.y.abs() > 0.99 {
            Vec3::X
        } else {
            (Vec3::Y - along * along.y).normalize()
        };
        self.tinted(rgb, |b| {
            b.tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), thick, thick))
        });
    }

    /// A flat stroke on a face, from and to `(along, height)`, so wide.
    pub(super) fn ch_stroke(&mut self, rgb: u32, face: Face, from: Vec2, to: Vec2, wide: f32, proud: f32) {
        let way = (to - from).normalize_or(Vec2::X);
        let side = way.perp() * wide / 2.0;
        let corner = |p: Vec2| face.point(p.x, p.y, proud);
        self.tinted(rgb, |b| {
            b.quad(
                [
                    corner(from - side),
                    corner(to - side),
                    corner(to + side),
                    corner(from + side),
                ],
                face.out(),
            )
        });
    }

    /// A raised ring on a face.
    pub(super) fn ch_ring(
        &mut self,
        rgb: u32,
        face: Face,
        along: f32,
        height: f32,
        radius: f32,
        wide: f32,
        proud: f32,
    ) {
        let point =
            |i: usize| Vec2::new(along, height) + Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * radius;
        for i in 0..16 {
            self.ch_stroke(rgb, face, point(i), point(i + 1), wide, proud);
        }
    }

    /// A half disc standing on a face, for the head of an arch.
    pub(super) fn ch_arch(&mut self, rgb: u32, face: Face, along: f32, height: f32, radius: f32, proud: f32) {
        let rim = |i: usize| {
            let way = Vec2::from_angle(i as f32 / 12.0 * PI) * radius;
            face.point(along + way.x, height + way.y, proud)
        };
        let middle = face.point(along, height, proud);
        self.tinted(rgb, |b| {
            for i in 0..12 {
                b.triangle([middle, rim(i), rim(i + 1)], face.out());
            }
        });
    }

    /// Words in Roman capitals, centred on `along`, `tall` high and `long` from end to end.
    pub(super) fn ch_carve(
        &mut self,
        rgb: u32,
        face: Face,
        along: f32,
        height: f32,
        tall: f32,
        long: f32,
        words: &str,
    ) {
        let natural: f32 = words.chars().map(|c| glyph(c).0 + 0.22).sum::<f32>() - 0.22;
        let scale = long / natural;
        let mut left = -long / 2.0;
        for c in words.chars() {
            let (width, strokes) = glyph(c);
            for &([x0, y0, x1, y1], thick) in strokes {
                let end =
                    |x: f32, y: f32| Vec2::new(face.aside(along, left + x * width * scale), height + (y - 0.5) * tall);
                self.ch_stroke(rgb, face, end(x0, y0), end(x1, y1), tall * thick, 0.012);
            }
            left += (width + 0.22) * scale;
        }
    }
}

type Strokes = &'static [([f32; 4], f32)];

/// The width of a capital, in the parts of its height, and its strokes from `x0, y0` to `x1, y1`, each in the
/// parts of the width and height, with how thick it is.
fn glyph(c: char) -> (f32, Strokes) {
    const THICK: f32 = 0.135;
    const THIN: f32 = 0.075;
    const fn s(x0: f32, y0: f32, x1: f32, y1: f32, t: f32) -> ([f32; 4], f32) {
        ([x0, y0, x1, y1], t)
    }
    match c {
        'M' => (
            1.0,
            const {
                &[
                    s(0.08, 0.0, 0.13, 1.0, THIN),
                    s(0.13, 1.0, 0.5, 0.05, THICK),
                    s(0.5, 0.05, 0.87, 1.0, THIN),
                    s(0.87, 1.0, 0.94, 0.0, THICK),
                    s(-0.02, 0.02, 0.2, 0.02, THIN),
                    s(0.82, 0.02, 1.04, 0.02, THIN),
                ]
            },
        ),
        'A' => (
            0.85,
            const {
                &[
                    s(0.05, 0.0, 0.5, 1.0, THIN),
                    s(0.5, 1.0, 0.95, 0.0, THICK),
                    s(0.22, 0.33, 0.78, 0.33, THIN),
                    s(-0.04, 0.02, 0.17, 0.02, THIN),
                    s(0.82, 0.02, 1.05, 0.02, THIN),
                ]
            },
        ),
        'C' => (
            0.85,
            const {
                &[
                    s(0.95, 0.8, 0.72, 0.97, THIN),
                    s(0.72, 0.97, 0.36, 0.97, THIN),
                    s(0.36, 0.97, 0.1, 0.76, THICK),
                    s(0.08, 0.76, 0.08, 0.24, THICK),
                    s(0.1, 0.24, 0.36, 0.03, THICK),
                    s(0.36, 0.03, 0.72, 0.03, THIN),
                    s(0.72, 0.03, 0.95, 0.2, THIN),
                ]
            },
        ),
        'O' => (
            0.95,
            const {
                &[
                    s(0.32, 0.97, 0.68, 0.97, THIN),
                    s(0.68, 0.97, 0.91, 0.74, THIN),
                    s(0.92, 0.76, 0.92, 0.24, THICK),
                    s(0.91, 0.26, 0.68, 0.03, THIN),
                    s(0.68, 0.03, 0.32, 0.03, THIN),
                    s(0.32, 0.03, 0.09, 0.26, THIN),
                    s(0.08, 0.24, 0.08, 0.76, THICK),
                    s(0.09, 0.74, 0.32, 0.97, THIN),
                ]
            },
        ),
        'N' => (
            0.85,
            const {
                &[
                    s(0.1, 0.0, 0.1, 1.0, THIN),
                    s(0.1, 1.0, 0.9, 0.0, THICK),
                    s(0.9, 0.0, 0.9, 1.0, THIN),
                    s(-0.02, 0.02, 0.22, 0.02, THIN),
                ]
            },
        ),
        'I' => (
            0.3,
            const {
                &[
                    s(0.5, 0.0, 0.5, 1.0, THICK),
                    s(0.05, 0.02, 0.95, 0.02, THIN),
                    s(0.05, 0.98, 0.95, 0.98, THIN),
                ]
            },
        ),
        'T' => (
            0.75,
            const {
                &[
                    s(0.5, 0.0, 0.5, 1.0, THICK),
                    s(0.02, 0.96, 0.98, 0.96, THIN),
                    s(0.32, 0.02, 0.68, 0.02, THIN),
                ]
            },
        ),
        'Y' => (
            0.8,
            const {
                &[
                    s(0.05, 1.0, 0.5, 0.48, THICK),
                    s(0.95, 1.0, 0.5, 0.48, THIN),
                    s(0.5, 0.5, 0.5, 0.0, THICK),
                    s(0.32, 0.02, 0.68, 0.02, THIN),
                ]
            },
        ),
        'H' => (
            0.85,
            const {
                &[
                    s(0.12, 0.0, 0.12, 1.0, THICK),
                    s(0.88, 0.0, 0.88, 1.0, THICK),
                    s(0.12, 0.52, 0.88, 0.52, THIN),
                    s(0.0, 0.02, 0.26, 0.02, THIN),
                    s(0.74, 0.02, 1.0, 0.02, THIN),
                    s(0.0, 0.98, 0.26, 0.98, THIN),
                    s(0.74, 0.98, 1.0, 0.98, THIN),
                ]
            },
        ),
        'L' => (
            0.65,
            const {
                &[
                    s(0.16, 0.0, 0.16, 1.0, THICK),
                    s(0.16, 0.03, 0.95, 0.03, THIN),
                    s(0.95, 0.03, 0.98, 0.22, THIN),
                    s(0.0, 0.98, 0.34, 0.98, THIN),
                ]
            },
        ),
        '·' => (0.22, const { &[s(0.2, 0.5, 0.8, 0.5, THICK)] }),
        _ => (0.4, &[]),
    }
}
