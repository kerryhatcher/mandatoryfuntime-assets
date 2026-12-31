//! Shared geometry primitives for buildings and their grounds.

use glam::{Vec2, Vec3};

use super::parcel::Door;
use crate::city::{Mat, Scene};

/// A turned set of axes on the map: `u` and `v` are square to each other.
#[derive(Clone, Copy)]
pub struct Frame {
    pub origin: Vec2,
    pub u: Vec2,
    pub v: Vec2,
}

impl Frame {
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        self.origin + self.u * u + self.v * v
    }

    /// A rectangle from (`u0`, `v0`) to (`u1`, `v1`).
    pub fn rect(&self, [u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
        [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
            .map(|(u, v)| self.at(u, v).into())
            .to_vec()
    }

    pub fn outline(&self, corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
        corners.iter().map(|&[u, v]| self.at(u, v).into()).collect()
    }
}

/// Twice the area of an outline, which says which way it winds. It is measured from a corner of the outline: from the
/// map's origin, far away, the area of a strip a few centimetres wide is lost in the rounding.
fn winding(outline: &[[f32; 2]]) -> f32 {
    let from = |i: usize| Vec2::from(outline[i % outline.len()]) - Vec2::from(outline[0]);
    (0..outline.len()).map(|i| from(i).perp_dot(from(i + 1))).sum()
}

/// The same outline, wound as the drawing and the walls need it.
pub fn wound(mut outline: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    if winding(&outline) < 0.0 {
        outline.reverse();
    }
    outline
}

pub struct Part {
    pub mat: Mat,
    pub plan: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
    pub solid: bool,
}

/// A floor or a ramp: the plane that its top lies in, what it is covered in, and what is seen from below.
pub struct Slab {
    pub plan: Vec<[f32; 2]>,
    pub at: Vec3,
    pub slope: Vec2,
    pub thick: f32,
    pub top: Mat,
    pub under: Mat,
}

impl Slab {
    pub fn height(&self, p: Vec2) -> f32 {
        self.at.y + self.slope.dot(p - Vec2::new(self.at.x, self.at.z))
    }
}

/// Words on a wall, centred on `at` and read from the side that `out` points to.
pub struct Sign {
    pub text: String,
    pub mat: Mat,
    pub at: Vec3,
    pub out: Vec2,
    /// The size of one dot of a letter.
    pub pixel: f32,
}

#[derive(Default)]
pub struct Model {
    pub parts: Vec<Part>,
    pub slabs: Vec<Slab>,
    pub stairs: Vec<usize>,
    pub signs: Vec<Sign>,
    /// Where each lamp is, its brightness in lumens, and how far it reaches.
    pub lights: Vec<(Vec3, f32, f32)>,
    /// What is in the way and not drawn: plan, foot and top.
    pub felt: Vec<(Vec<[f32; 2]>, f32, f32)>,
}

impl Model {
    /// The edge of a floor or of steps from `a` to `b`, which nobody steps over.
    pub fn edge(&mut self, a: Vec2, b: Vec2, thick: f32, low: f32, high: f32) {
        self.felt.push((wound(Self::band(a, b, thick)), low, high));
    }

    /// Something that is in the way.
    pub fn solid(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.parts.push(Part {
            mat,
            plan: wound(plan),
            low,
            high,
            solid: true,
        });
    }

    /// Something that is only seen.
    pub fn show(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.parts.push(Part {
            mat,
            plan: wound(plan),
            low,
            high,
            solid: false,
        });
    }

    /// The plan of a band `thick` wide with its middle on the line from `a` to `b`.
    pub fn band(a: Vec2, b: Vec2, thick: f32) -> Vec<[f32; 2]> {
        let side = (b - a).normalize_or_zero().perp() * thick / 2.0;
        [a + side, b + side, b - side, a - side].map(Into::into).to_vec()
    }

    /// A band of stone round an outline: it stands `proud` of the wall, and goes `deep` in from there.
    #[allow(clippy::too_many_arguments)]
    pub fn course(&mut self, mat: Mat, outline: &[[f32; 2]], proud: f32, deep: f32, low: f32, high: f32) {
        let outline = wound(outline.to_vec());
        for i in 0..outline.len() {
            let (a, b) = (Vec2::from(outline[i]), Vec2::from(outline[(i + 1) % outline.len()]));
            let along = (b - a).normalize_or_zero();
            // An outline that is wound this way has its outside on this side.
            let out = -along.perp();
            let (a, b) = (a - along * proud, b + along * proud);
            let plan = [
                a + out * proud,
                b + out * proud,
                b + out * (proud - deep),
                a + out * (proud - deep),
            ];
            let dz = (i % 7) as f32 * 0.0004
                + if i == outline.len() - 1 && (i % 7) == 0 {
                    0.0002
                } else {
                    0.0
                };
            self.show(mat, plan.map(Into::into).to_vec(), low - dz, high - dz);
        }
    }

    /// A flat-roofed block: walls from `foot` to the roof, what the roof is covered in, and a coping up to `parapet`.
    #[allow(clippy::too_many_arguments)]
    pub fn mass(
        &mut self,
        wall: Mat,
        cover: Mat,
        coping: Mat,
        outline: Vec<[f32; 2]>,
        foot: f32,
        roof: f32,
        parapet: f32,
    ) {
        self.course(coping, &outline, 0.06, 0.36, roof - 0.25, parapet);
        self.show(cover, outline.clone(), roof, roof + 0.03);
        self.solid(wall, outline, foot, roof);
    }

    /// A straight wall from `a` to `b`, with openings. Each is from and to along the wall, in metres from `a`,
    /// and the heights of its foot and top.
    #[allow(clippy::too_many_arguments)] // A wall is that much.
    pub fn wall(&mut self, mat: Mat, a: Vec2, b: Vec2, thick: f32, low: f32, high: f32, openings: &[[f32; 4]]) {
        let (length, along) = (a.distance(b), (b - a).normalize_or_zero());
        // The wall is cut at every side of every opening, and each piece keeps the heights that no opening takes.
        let mut cuts: Vec<f32> = openings
            .iter()
            .flat_map(|o| [o[0], o[1]])
            .chain([0.0, length])
            .map(|s| s.clamp(0.0, length))
            .collect();
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        for pair in cuts.windows(2) {
            let middle = (pair[0] + pair[1]) / 2.0;
            let mut gaps: Vec<[f32; 2]> = openings
                .iter()
                .filter(|o| middle > o[0] && middle < o[1])
                .map(|o| [o[2], o[3]])
                .collect();
            gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let plan = Self::band(a + along * pair[0], a + along * pair[1], thick);
            let mut from = low;
            for [foot, top] in gaps.into_iter().chain([[high, high]]) {
                if foot.min(high) - from > 0.02 {
                    self.solid(mat, plan.clone(), from, foot.min(high));
                }
                from = from.max(top);
            }
        }
    }

    /// A level floor with its top at `y`.
    pub fn floor(&mut self, plan: Vec<[f32; 2]>, y: f32, thick: f32, top: Mat, under: Mat) {
        let at = Vec3::new(plan[0][0], y, plan[0][1]);
        self.slabs.push(Slab {
            plan: wound(plan),
            at,
            slope: Vec2::ZERO,
            thick,
            top,
            under,
        });
    }

    /// A sloping floor over a band `wide` across, from `a` at the height `y0` to `b` at `y1`.
    #[allow(clippy::too_many_arguments)]
    pub fn ramp(&mut self, a: Vec2, b: Vec2, wide: f32, y0: f32, y1: f32, thick: f32, top: Mat, under: Mat) {
        let along = (b - a).normalize_or_zero();
        let slope = along * (y1 - y0) / a.distance(b);
        self.slabs.push(Slab {
            plan: wound(Self::band(a, b, wide)),
            at: Vec3::new(a.x, y0, a.y),
            slope,
            thick,
            top,
            under,
        });
    }

    /// The strips that a door shuts against, which hide the gaps round it. They are on the side that it does not swing
    /// to. The latch has one too, unless another leaf meets it there.
    pub fn stops(&mut self, door: &Door, latch: bool) {
        let at = Vec2::new(door.hinge.x, door.hinge.z) - door.into * 0.045;
        let (low, high, far) = (door.hinge.y, door.hinge.y + door.height, door.width);
        let mut strip = |from: f32, to: f32, low: f32, high: f32, thick: f32| {
            self.show(
                door.mat,
                Self::band(at + door.along * from, at + door.along * to, thick),
                low,
                high,
            )
        };
        strip(-0.06, 0.02, low, high - 0.026, 0.018);
        if latch {
            strip(far - 0.02, far + 0.06, low, high - 0.026, 0.018);
        }
        strip(
            -0.06,
            if latch { far + 0.06 } else { far },
            high - 0.03,
            high + 0.06,
            0.02,
        );
    }

    /// Words on a wall.
    pub fn sign(&mut self, text: &str, mat: Mat, at: Vec2, y: f32, out: Vec2, pixel: f32) {
        self.signs.push(Sign {
            text: text.to_uppercase(),
            mat,
            at: Vec3::new(at.x, y, at.y),
            out: out.normalize(),
            pixel,
        });
    }

    pub fn light(&mut self, at: Vec2, y: f32, lumens: f32, reach: f32) {
        self.lights.push((Vec3::new(at.x, y, at.y), lumens, reach));
    }

    /// The floor whose top is under `p`, the highest that is no higher than `below`.

    /// Draws all of it.
    pub(in crate::city) fn draw(&self, s: &mut Scene) {
        s.gameplay.model(self);
        for part in &self.parts {
            let (low, high) = (part.low.min(part.high), part.low.max(part.high));
            if high - low <= 1e-4 {
                continue;
            }
            let batch = s.mat(part.mat);
            batch.walls(&part.plan, low, high);
            batch.sheet(&part.plan, high, true);
            batch.sheet(&part.plan, low, false);
        }
        for slab in &self.slabs {
            slab.draw(s);
        }
        for sign in &self.signs {
            let out = Vec3::new(sign.out.x, 0.0, sign.out.y);
            let right = Vec3::Y.cross(out);
            s.letters(sign.mat, &sign.text, sign.at, right, out, sign.pixel);
        }
    }
}

impl Slab {
    fn draw(&self, s: &mut Scene) {
        let corner = |p: [f32; 2], drop: f32| Vec3::new(p[0], self.height(p.into()) - drop, p[1]);
        let normal = Vec3::new(-self.slope.x, 1.0, -self.slope.y).normalize();
        for t in crate::batch::triangulate(&self.plan) {
            s.mat(self.top).triangle(t.map(|i| corner(self.plan[i], 0.0)), normal);
            s.mat(self.under)
                .triangle(t.map(|i| corner(self.plan[i], self.thick)), -normal);
        }
        for (a, b) in crate::batch::edges(&self.plan) {
            let (p, q) = ([a.x, a.z], [b.x, b.z]);
            s.mat(self.under).quad(
                [
                    corner(p, 0.0),
                    corner(q, 0.0),
                    corner(q, self.thick),
                    corner(p, self.thick),
                ],
                crate::batch::outward(a, b),
            );
        }
    }
}
