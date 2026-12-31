//! Open lots and small car parks, given as tables: what covers the ground, the painted lines, kerbs, walls, hedges and shrubs.
//! Cars are left out, as they do not stay.

use glam::{IVec2, Vec2, Vec3};

use super::{
    kit::Model,
    outdoors::{self, pieces, up},
    yard,
};
use crate::{
    city::{Mat, Scene},
    map,
};

/// A wall or kerb along a line: its thickness, how high it stands over the ground, and what is on its top.
pub struct Edge {
    pub mat: Mat,
    pub line: &'static [[f32; 2]],
    pub thick: f32,
    pub high: f32,
}

pub struct Lot {
    /// Surfaces, each over those before it. The flag says whether it is paved, so that no tree grows there.
    pub ground: &'static [(Mat, &'static [[f32; 2]], bool)],
    /// Painted lines, from and to.
    pub lines: &'static [[[f32; 2]; 2]],
    pub edges: &'static [Edge],
    /// Clipped hedges: the line of the middle, the width and the height.
    pub hedges: &'static [(&'static [[f32; 2]], f32, f32)],
    /// Shrubs: place, size and leaf.
    pub shrubs: &'static [([f32; 2], f32, Mat)],
}

fn points(line: &[[f32; 2]]) -> Vec<Vec2> {
    line.iter().map(|&p| p.into()).collect()
}

impl Lot {
    pub(in crate::city) fn lay(&self, s: &mut Scene, tile: IVec2) {
        for (i, &(mat, outline, _)) in self.ground.iter().enumerate() {
            s.lay(tile, mat, outline, 1 + i as i32);
        }
        for &[a, b] in self.lines {
            s.lay(
                tile,
                Mat::Trim,
                &Model::band(a.into(), b.into(), 0.1),
                1 + self.ground.len() as i32,
            );
        }
    }

    pub(in crate::city) fn draw(&self, s: &mut Scene) {
        for e in self.edges {
            yard::low_wall(s, &points(e.line), e.thick, [0.4, e.high], e.mat);
        }
        for &(line, wide, high) in self.hedges {
            for (seg_idx, (a, b)) in pieces(&points(line), 1.2).into_iter().enumerate() {
                let along = (b - a).normalize();
                let dz = (seg_idx % 2) as f32 * 0.0006;
                let size = Vec3::new(a.distance(b) + 0.02, high + 0.2 + dz, wide + dz);
                s.mat(Mat::DarkLeaf).block(
                    up((a + b) / 2.0, high / 2.0 - 0.1),
                    Vec3::new(along.x, 0.0, along.y),
                    size,
                );
            }
        }
        for &(p, size, leaf) in self.shrubs {
            outdoors::shrub(s, p.into(), size, leaf);
        }
    }
}

/// A wall that holds back a bank: from below its foot up to a level top for each piece, a little over the higher side.
pub(in crate::city) fn retaining(s: &mut Scene, mat: Mat, line: &[[f32; 2]], thick: f32, over: f32) {
    for (seg_idx, (a, b)) in pieces(&points(line), 1.5).into_iter().enumerate() {
        let (low, high) = banks(a, b);
        let along = (b - a).normalize();
        let middle = (a + b) / 2.0;
        let dz = (seg_idx % 2) as f32 * 0.0006;
        s.mat(mat).block(
            Vec3::new(middle.x, (low - 0.3 + high + over + dz) / 2.0, middle.y),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(a.distance(b) + 0.01, high + over + dz - low + 0.3, thick + dz),
        );
    }
}

/// The ground on the lower and the higher side of a piece of wall.
fn banks(a: Vec2, b: Vec2) -> (f32, f32) {
    let side = (b - a).normalize_or_zero().perp() * 1.3;
    let middle = (a + b) / 2.0;
    let (p, q) = (map::ground(middle + side), map::ground(middle - side));
    (p.min(q), p.max(q))
}
