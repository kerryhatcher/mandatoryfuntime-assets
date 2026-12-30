//! The street fronts of downtown: what each building looks like in the county's photos. Each is in
//! the folder of its parcel, in `world/parcels`. `city.rs` draws them.

use std::sync::LazyLock;

use crate::types::*;

use crate::{
    batch::edges,
    city::{Mat, world},
    map,
};

/// The windows on the upper floors.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Windows {
    None,
    Sash,
    Wide,
    Arched,
    /// Narrow strips of glass, from the first floor to the top.
    Strips,
    /// A band of glass along each floor.
    Ribbon,
    /// Bays that stand out from the wall.
    Bays,
    /// The open decks of a car park.
    Decks,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Top {
    None,
    Line,
    Cornice,
    Corbels,
    Gable,
}

/// What a front has at street level.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Street {
    Shop,
    Awning(Mat),
    Arches,
    /// A door between ordinary windows.
    Door,
    /// The same behind a porch, one or two floors tall.
    Porch(u32),
    /// The same behind columns as tall as the building.
    Portico,
    /// Wide openings for cars.
    Garage,
    Shutters,
}

pub struct StreetFront {
    /// The two ends of the wall, in block coordinates.
    pub line: [Vec2; 2],
    /// How far back the building goes behind it, if it is one of several that the map draws as one. Else 0.
    /// Only tools/osm_to_city.py needs it.
    #[allow(dead_code)]
    pub depth: f32,
    pub storeys: u32,
    pub wall: Mat,
    pub base: Mat,
    pub trim: Mat,
    pub windows: Windows,
    /// How many there are on a floor.
    pub count: u32,
    pub top: Top,
    pub street: Street,
    pub roof: Roof,
}

/// A building's roof, as the photos show it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Roof {
    Flat,
    Gable,
    Hip,
    /// The photos do not settle it, so the map's own shape stays.
    AsMapped,
    Tile,
    GreenTile,
}

impl Roof {
    /// What a pitched roof is covered with.
    pub fn mat(self) -> Mat {
        match self {
            Roof::GreenTile => Mat::Ivy,
            Roof::Tile => Mat::Terracotta,
            Roof::Flat | Roof::Gable | Roof::Hip | Roof::AsMapped => Mat::Slate,
        }
    }
}

pub static FRONTS: LazyLock<Vec<&'static StreetFront>> = LazyLock::new(|| world::fronts().collect());

impl StreetFront {
    pub fn middle(&self) -> Vec2 {
        (self.line[0] + self.line[1]) / 2.0
    }

    /// How far along the wall from `a` to `b` this front starts and ends, if it is on it.
    /// A front that almost fills its wall fills it all.
    pub fn span(&self, a: Vec2, b: Vec2) -> Option<(f32, f32)> {
        if map::distance_to_line(self.middle(), a, b) > 0.8 {
            return None;
        }
        let (length, way) = (a.distance(b), (b - a).normalize_or_zero());
        let ends = self.line.map(|p| (p - a).dot(way));
        let (from, to) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        // A wall that crosses the front's line at its middle is not its wall.
        if to - from < 0.9 * self.line[0].distance(self.line[1]) || from < -1.5 || to > length + 1.5 {
            return None;
        }
        Some((
            if from < 1.2 { 0.0 } else { from },
            if to > length - 1.2 { length } else { to },
        ))
    }
}

/// The fronts of a building. The one with the longest wall comes first.
pub fn of(outline: &[[f32; 2]]) -> Vec<&'static StreetFront> {
    let near = |f: &&StreetFront| Vec2::from(outline[0]).distance(f.middle()) < 250.0;
    let mut found: Vec<_> = FRONTS
        .iter()
        .copied()
        .filter(near)
        .filter(|f| edges(outline).any(|(a, b)| f.span(a.xz(), b.xz()).is_some()))
        .collect();
    found.sort_by(|a, b| b.line[0].distance(b.line[1]).total_cmp(&a.line[0].distance(a.line[1])));
    found
}
