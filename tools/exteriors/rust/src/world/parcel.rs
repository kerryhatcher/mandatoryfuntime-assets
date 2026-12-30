//! What a parcel's folder can hold.

pub use glam::vec2;
use glam::{IVec2, Vec2, Vec3};

use crate::city::{Building, Scene};
pub use crate::{
    city::Mat,
    fronts::{Roof, Street, StreetFront, Top, Windows},
};

/// A lot in the county's records, with what stands on it.
pub struct Parcel {
    /// The county's parcel numbers, as at qpublic.schneidercorp.com. Empty if not recorded yet.
    #[allow(dead_code)] // For people, and the tests.
    pub numbers: &'static [&'static str],
    /// The street address, or nothing if it is not recorded yet.
    #[allow(dead_code)] // For people. The game does not show it yet.
    pub address: &'static str,
    /// How each thing here is known. Empty means that nobody has written it down yet, not that all is well.
    /// What `fronts` says of itself need not be repeated.
    #[allow(dead_code)] // For people, and the tests.
    pub evidence: &'static [Evidence],
    /// Walls on the street, on buildings that the map draws. Their looks were seen in the county's photos.
    /// Their lines are OpenStreetMap's (ODbL 1.0), and the points that divide a row between its owners are where the
    /// county's lot lines meet them. tools/fronts.py reads these too, so keep one field to a line.
    pub fronts: &'static [StreetFront],
    /// Buildings drawn by hand, in place of the map's.
    pub(in crate::city) buildings: &'static [&'static Building<'static>],
    /// Draws whatever else is there.
    pub(in crate::city) extras: Option<fn(&mut Scene)>,
    /// A model in full detail, in place of a building on the map.
    pub detail: Option<&'static Detail>,
    /// Places inside more buildings on the map that `detail` takes the place of, for a model of several buildings.
    pub also: &'static [Vec2],
}

impl Parcel {
    pub const EMPTY: Parcel = Parcel {
        numbers: &[],
        address: "",
        evidence: &[],
        fronts: &[],
        buildings: &[],
        extras: None,
        detail: None,
        also: &[],
    };
}

/// How one thing about a parcel is known, such as the heights of its roofs.
#[allow(dead_code)] // For people, and the tests.
pub struct Evidence {
    pub what: &'static str,
    pub known: Known,
    /// The survey or photo it comes from. Only a guess can do without.
    pub from: &'static str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Known {
    /// From a survey, lidar, a tape, or traced over the county's scaled aerial photo.
    Measured,
    /// Judged by eye from a photo, or taken only from OpenStreetMap.
    Seen,
    /// Anything else.
    Guess,
}

/// Something above the ground that a player can stand on: a storey, or a ramp between two.
pub struct Floor {
    pub plan: Vec<[f32; 2]>,
    /// A point on it, and how much it rises for each metre along x and z.
    pub at: Vec3,
    pub slope: Vec2,
    /// From its top to its underside, which a head cannot pass through.
    pub thick: f32,
}

impl Floor {
    /// The height of its top at `p`.
    pub fn height(&self, p: Vec2) -> f32 {
        self.at.y + self.slope.dot(p - Vec2::new(self.at.x, self.at.z))
    }
}

/// Something solid between two heights.
pub struct Wall {
    pub plan: Vec<[f32; 2]>,
    pub low: f32,
    pub high: f32,
}

/// What to add to the panes of a door that is glass from its head almost to its foot.
pub const ALL_GLASS: usize = 100;

/// A door that a player can open and shut. Places are on the map, and heights above the lab's floor.
pub struct Door {
    /// A name for the agent endpoint, and what the player sees.
    pub id: &'static str,
    pub label: &'static str,
    /// The foot of its hinge.
    pub hinge: Vec3,
    /// The level directions from the hinge along the shut door, and to the side that it opens to.
    pub along: Vec2,
    pub into: Vec2,
    pub width: f32,
    pub height: f32,
    pub mat: Mat,
    /// How many panes of glass its upper half has, side by side. With `ALL_GLASS` more, they go down to a low rail.
    pub panes: usize,
    /// Whether it is open at the start.
    pub open: bool,
}

/// A model that takes the place of one building on the map.
pub struct Detail {
    /// A place inside that building.
    pub at: Vec2,
    /// Whether it stands where the map has no building, and so takes the place of none.
    pub open_ground: bool,
    pub cellars: fn() -> Vec<(Vec<[f32; 2]>, f32)>,
    pub doors: fn() -> Vec<Door>,
    /// The plan and the highest point of each part, above the lab's floor.
    pub tops: fn() -> Vec<(Vec<[f32; 2]>, f32)>,
    /// Draws all that stands there, in full.
    pub(in crate::city) contents: fn(&mut Scene),
    /// Draws the part of its paths that is in a tile.
    pub(in crate::city) ground: fn(&mut Scene, IVec2),
}
