//! Where the roads of the map meet. Each road is only a line with a width, so this finds where
//! one must leave off its paint for another that crosses it, and where their kerbs make a corner
//! that is rounded off. The traced streets of downtown have their junctions drawn by hand.

use glam::{IVec2, Vec2};
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Stretch {
    a: Vec2,
    b: Vec2,
    half: f32,
    marked: bool,
    sidewalks: bool,
}

/// The straight stretches of the roads in one part of town.
pub struct Junctions {
    all: Vec<Stretch>,
    squares: HashMap<IVec2, Vec<usize>>,
}

/// A corner between two roads: the asphalt that rounds it off, and the pavement behind that.
pub struct Corner {
    /// The middle of the curve, and its radius. The pavement is on the side of the middle.
    pub centre: Vec2,
    pub radius: f32,
    /// Where the middles of the two roads cross.
    pub at: Vec2,
    pub asphalt: Vec<[f32; 2]>,
    pub walk: Option<Vec<[f32; 2]>>,
}
