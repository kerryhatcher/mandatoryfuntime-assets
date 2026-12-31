//! Shapes that the large public buildings are made of: windows of many panes, arches, round
//! columns and pitched roofs. A `Face` places them on a wall that runs along x or z.

use std::f32::consts::PI;

use crate::types::*;

use super::kit::{Frame, wound};
use crate::{
    batch::Batch,
    city::{Mat, Scene},
    map,
};

/// A wall seen from outside. Places on it are metres to the viewer's right of its middle, heights
/// above the building's floor, and metres out from it.
#[derive(Clone, Copy)]
pub(in crate::city) struct Face {
    middle: Vec3,
    pub right: Vec3,
    pub out: Vec3,
}

impl Face {
    fn new(x: f32, z: f32, floor: f32, out: Vec3) -> Self {
        Face {
            middle: Vec3::new(x, floor, z),
            right: Vec3::Y.cross(out),
            out,
        }
    }

    /// Faces -x, at this x, with its middle at this z. The viewer's right is +z.
    pub fn west(x: f32, z: f32, floor: f32) -> Self {
        Self::new(x, z, floor, Vec3::NEG_X)
    }

    /// Faces +x. The viewer's right is -z.
    pub fn east(x: f32, z: f32, floor: f32) -> Self {
        Self::new(x, z, floor, Vec3::X)
    }

    /// Faces -z. The viewer's right is -x.
    pub fn north(x: f32, z: f32, floor: f32) -> Self {
        Self::new(x, z, floor, Vec3::NEG_Z)
    }

    /// Faces +z. The viewer's right is +x.
    pub fn south(x: f32, z: f32, floor: f32) -> Self {
        Self::new(x, z, floor, Vec3::Z)
    }

    /// A wall that may run any way, with the viewer's left end at `from` and the right one at `to`.
    pub fn between(from: Vec2, to: Vec2, floor: f32) -> Self {
        let right = (to - from).normalize();
        let middle = (from + to) / 2.0;
        Self::new(
            middle.x,
            middle.y,
            floor,
            Vec3::new(right.x, 0.0, right.y).cross(Vec3::Y),
        )
    }

    pub fn at(self, aside: f32, height: f32, forward: f32) -> Vec3 {
        self.middle + self.right * aside + Vec3::Y * height + self.out * forward
    }
}

/// One wall of a building that is laid out in a `Frame`. Places along it are the frame's own `u` or `v`.
#[derive(Clone, Copy)]
pub(in crate::city) struct Front {
    pub face: Face,
    sign: f32,
}

impl Front {
    /// The wall at this `u` that faces the way that `u` grows, or the other way.
    pub fn at_u(frame: &Frame, u: f32, ahead: bool) -> Self {
        let (from, to) = (frame.at(u, 1.0), frame.at(u, -1.0));
        if ahead {
            Front {
                face: Face::between(from, to, 0.0),
                sign: -1.0,
            }
        } else {
            Front {
                face: Face::between(to, from, 0.0),
                sign: 1.0,
            }
        }
    }

    /// As `at_u`, for a wall that faces along `v`.
    pub fn at_v(frame: &Frame, v: f32, ahead: bool) -> Self {
        let (from, to) = (frame.at(-1.0, v), frame.at(1.0, v));
        if ahead {
            Front {
                face: Face::between(from, to, 0.0),
                sign: 1.0,
            }
        } else {
            Front {
                face: Face::between(to, from, 0.0),
                sign: -1.0,
            }
        }
    }

    /// How far a place along the wall is to the viewer's right of the face's middle.
    pub fn aside(self, along: f32) -> f32 {
        along * self.sign
    }
}

/// The lowest ground under an outline, a metre down, for the foot of walls that stand on a slope.
pub(in crate::city) fn foot(outline: &[[f32; 2]]) -> f32 {
    outline.iter().map(|&p| map::ground(p.into())).fold(f32::MAX, f32::min) - 1.0
}

impl Scene {
    /// A box on a wall, `wide` and from `low` to `high`, with its back at `back` metres out and `thick`.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::city) fn on_face(
        &mut self,
        mat: Mat,
        face: Face,
        aside: f32,
        (low, high): (f32, f32),
        wide: f32,
        back: f32,
        thick: f32,
    ) {
        let middle = face.at(aside, (low + high) / 2.0, back + thick / 2.0);
        if matches!(mat, Mat::LitWindow) {
            self.gameplay.window(middle, face.out, [wide, high - low, thick]);
        }
        self.mat(mat)
            .block(middle, face.right, Vec3::new(wide, high - low, thick));
    }

    /// A window of `across` by `up` panes, with its frame and bars of `frame`.
    pub(in crate::city) fn glazing(
        &mut self,
        face: Face,
        aside: f32,
        (low, high): (f32, f32),
        wide: f32,
        (across, up): (usize, usize),
        frame: Mat,
    ) {
        let glass = if self.random() < 0.18 {
            Mat::LitWindow
        } else {
            Mat::Glass
        };
        self.on_face(glass, face, aside, (low, high), wide, 0.0, 0.05);
        self.on_face(frame, face, aside, (high - 0.12, high), wide, 0.0, 0.11);
        self.on_face(frame, face, aside, (low, low + 0.12), wide, 0.0, 0.11);
        for i in 0..=across {
            let x = aside + wide * (i as f32 / across as f32 - 0.5);
            let thick = if i == 0 || i == across { 0.14 } else { 0.07 };
            self.on_face(frame, face, x, (low, high), thick, 0.0, 0.09);
        }
        for i in 1..up {
            let y = low + (high - low) * i as f32 / up as f32;
            self.on_face(frame, face, aside, (y - 0.03, y + 0.03), wide, 0.0, 0.09);
        }
    }

    /// A box on a front: `on_face`, at a place along it.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::city) fn on_front(
        &mut self,
        mat: Mat,
        front: Front,
        along: f32,
        heights: (f32, f32),
        wide: f32,
        back: f32,
        thick: f32,
    ) {
        self.on_face(mat, front.face, front.aside(along), heights, wide, back, thick);
    }

    /// A window with a sill under it.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::city) fn sash(
        &mut self,
        front: Front,
        along: f32,
        (low, high): (f32, f32),
        wide: f32,
        panes: (usize, usize),
        frame: Mat,
        sill: Mat,
    ) {
        self.glazing(front.face, front.aside(along), (low, high), wide, panes, frame);
        self.on_front(sill, front, along, (low - 0.14, low), wide + 0.2, 0.0, 0.16);
    }

    /// The part of a surface that is in a tile, whichever way its outline runs.
    pub(in crate::city) fn lay(&mut self, tile: IVec2, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        self.paint_in(tile, mat, &wound(outline.to_vec()), layer);
    }

    /// The part of a path that is in a tile, with its corners rounded.
    pub(in crate::city) fn lay_path(&mut self, tile: IVec2, mat: Mat, line: &[Vec2], wide: f32, layer: i32) {
        for pair in line.windows(2) {
            self.lay(tile, mat, &super::kit::Model::band(pair[0], pair[1], wide), layer);
        }
        for &p in line.iter().skip(1).take(line.len().saturating_sub(2)) {
            let round: Vec<[f32; 2]> = (0..10)
                .map(|i| (p + Vec2::from_angle(i as f32 * PI / 5.0) * wide / 2.0).into())
                .collect();
            self.lay(tile, mat, &round, layer);
        }
    }

    /// A half disc standing on its flat side, `forward` metres out from a wall.
    pub(in crate::city) fn lunette(
        &mut self,
        mat: Mat,
        face: Face,
        aside: f32,
        spring: f32,
        radius: f32,
        forward: f32,
    ) {
        self.half_round(mat, face.at(aside, spring, forward), face.right, face.out, radius);
    }

    /// The curved band of an arch: from `spring` up, with its inner edge at `radius`.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::city) fn arch_band(
        &mut self,
        mat: Mat,
        face: Face,
        aside: f32,
        spring: f32,
        radius: f32,
        wide: f32,
        thick: f32,
    ) {
        const PARTS: usize = 12;
        let middle = radius + wide / 2.0;
        for i in 0..PARTS {
            let turn = (i as f32 + 0.5) * PI / PARTS as f32;
            let (s, c) = turn.sin_cos();
            let at = face.at(aside + c * middle, spring + s * middle, thick / 2.0);
            let along = face.right * -s + Vec3::Y * c;
            let up = face.right * c + Vec3::Y * s;
            let length = (radius + wide) * PI / PARTS as f32 + 0.02;
            self.mat(mat)
                .tilted_block(at, along, up, Vec3::new(length, wide, thick));
        }
    }

    /// A straight bar between two places on a wall, `thick` square.
    pub(in crate::city) fn bar(
        &mut self,
        mat: Mat,
        face: Face,
        (a0, y0): (f32, f32),
        (a1, y1): (f32, f32),
        forward: f32,
        thick: f32,
    ) {
        let (from, to) = (face.at(a0, y0, forward), face.at(a1, y1, forward));
        let along = (to - from).normalize();
        let up = face.out.cross(along).normalize();
        self.mat(mat)
            .tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), thick, thick));
    }

    /// A round, upright closed shaft about `at`, its radius going from `r0` at the bottom to `r1` at the top.
    pub(in crate::city) fn shaft(&mut self, mat: Mat, at: Vec2, (low, high): (f32, f32), (r0, r1): (f32, f32)) {
        const SIDES: usize = 14;
        if (high - low).abs() <= 1e-5 || (r0 <= 1e-5 && r1 <= 1e-5) {
            return;
        }
        let corner = |i: usize, radius: f32, y: f32| {
            let way = Vec2::from_angle((i % SIDES) as f32 * 2.0 * PI / SIDES as f32) * radius;
            Vec3::new(at.x + way.x, y, at.y + way.y)
        };
        for i in 0..SIDES {
            let j = (i + 1) % SIDES;
            let quad = [
                corner(i, r0, low),
                corner(j, r0, low),
                corner(j, r1, high),
                corner(i, r1, high),
            ];
            let way = Vec2::from_angle((i as f32 + 0.5) * 2.0 * PI / SIDES as f32);
            let normal = Vec3::new(way.x, (r0 - r1) / (high - low), way.y).normalize();
            if r0 <= 1e-5 {
                self.mat(mat)
                    .triangle([Vec3::new(at.x, low, at.y), quad[2], quad[3]], normal);
            } else if r1 <= 1e-5 {
                self.mat(mat)
                    .triangle([quad[0], quad[1], Vec3::new(at.x, high, at.y)], normal);
            } else {
                self.mat(mat).quad(quad, normal);
            }
            if r1 > 1e-5 {
                self.mat(mat)
                    .triangle([quad[2], quad[3], Vec3::new(at.x, high, at.y)], Vec3::Y);
            }
            if r0 > 1e-5 {
                self.mat(mat)
                    .triangle([quad[0], quad[1], Vec3::new(at.x, low, at.y)], Vec3::NEG_Y);
            }
        }
    }

    /// A flat-sided slope from three or four corners, facing up.
    pub(in crate::city) fn slope(&mut self, mat: Mat, corners: &[Vec3]) {
        let normal = (corners[1] - corners[0])
            .cross(corners[corners.len() - 1] - corners[0])
            .normalize_or(Vec3::Y);
        let normal = if normal.y < 0.0 { -normal } else { normal };
        for i in 2..corners.len() {
            self.mat(mat).triangle([corners[0], corners[i - 1], corners[i]], normal);
        }
    }

    /// A closed hipped roof over a rectangle, from the eaves to a ridge along its longer side.
    pub(in crate::city) fn hip(&mut self, mat: Mat, [x0, z0, x1, z1]: [f32; 4], eaves: f32, ridge: f32) {
        let half = (x1 - x0).min(z1 - z0) / 2.0;
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let [a, b, c, d] = [p(x0, eaves, z0), p(x1, eaves, z0), p(x1, eaves, z1), p(x0, eaves, z1)];
        if x1 - x0 >= z1 - z0 {
            let middle = (z0 + z1) / 2.0;
            let (e, f) = (p(x0 + half, ridge, middle), p(x1 - half, ridge, middle));
            self.slope(mat, &[a, b, f, e]);
            self.slope(mat, &[c, d, e, f]);
            self.slope(mat, &[d, a, e]);
            self.slope(mat, &[b, c, f]);
        } else {
            let middle = (x0 + x1) / 2.0;
            let (e, f) = (p(middle, ridge, z0 + half), p(middle, ridge, z1 - half));
            self.slope(mat, &[d, a, e, f]);
            self.slope(mat, &[b, c, f, e]);
            self.slope(mat, &[a, b, e]);
            self.slope(mat, &[c, d, f]);
        }
        self.mat(mat).quad([a, b, c, d], Vec3::NEG_Y);
    }
}

/// A block of a building as it looks from afar.
pub(in crate::city) fn mass(batch: &mut Batch, plan: &[[f32; 2]], low: f32, high: f32) {
    let plan = wound(plan.to_vec());
    batch.walls(&plan, low, high);
    batch.sheet(&plan, high, true);
    batch.sheet(&plan, low, false);
}
