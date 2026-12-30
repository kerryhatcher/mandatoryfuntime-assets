//! The Ellamae Ellis League House, 1790 Waverland Drive: the house that the Macon architect drew for herself in 1940. It has
//! redwood boards that were never painted, a roof of shakes, and three levels half a flight apart: the living rooms, two
//! bedrooms above, and the garage below.
//!
//! The rooms follow the architect's drawings, so places in `plan` are given in pixels of the picture of her first floor
//! plan (`on`). `SITE` has `u` to the right along the front, as seen from the street, and `v` inward. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/ellamae-league-house.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors::{self},
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q062-0010"],
    address: "1790 Waverland Drive",
    evidence: &[
        Evidence {
            what: "Where the house stands, its ridges and eaves, the ground, the drive and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The rooms, walls, doors, windows and stairs, and how the rooms connect",
            known: Known::Measured,
            from: "The architect's own plans and elevations in the National Register nomination of 2005, scaled to the lidar, to about 0.3 m; what was built otherwise follows the photos",
        },
        Evidence {
            what: "The outside on all sides, the foyer, the living room, the dining room, the kitchen, the bath and the front bedroom, the deck and the terrace",
            known: Known::Seen,
            from: "The 17 photos of the nomination, August 2003, and a photo on Wikimedia Commons of 2015; heights scaled from the measured ones",
        },
        Evidence {
            what: "The colours inside, as the photos of the rooms are black and white",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The furniture of the back bedroom, the side of the kitchen with the range, and the closets",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside of the garage and of its half bath, and where the wall between them is",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-2438.0, -2822.0),
    open_ground: false,

    cellars: plan::cellars,
    doors: || plan::runs().iter().flat_map(runs::Run::doors).collect(),

    tops: roofs::tops,

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);
        roofs::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

/// The floors: the living rooms; the front bedroom, half a flight up; the back bedroom over the kitchen; the garage, and
/// the landing by its door.
const MAIN: f32 = 31.3;
const FRONT: f32 = 32.9;
const REAR: f32 = 34.2;
const GARAGE: f32 = 29.5;
const LANDING: f32 = 29.8;
/// The landing of the stair, a step under the front bedroom.
const TURN: f32 = 32.7;
/// The slate behind the house.
const TERRACE: f32 = 31.08;
/// The ceilings of the living rooms, the kitchen, the front bedroom, its bath, and the back bedroom.
const HIGH: f32 = 34.0;
const COOK: f32 = 33.9;
const SLEEP: f32 = 35.6;
const TUB: f32 = 34.78;
const REST: f32 = 36.45;

const BOARD: Ink = C(0x6a564a);
const CASING: Ink = C(0x57443a);
const WHITE: Ink = C(0xe0ddd2);
const BRICK: Ink = C(0x8b5a48);
const PLASTER: Ink = C(0xd8d0bd);
const BLUSH: Ink = C(0xcdbfa8);
const PAPER: Ink = C(0xa9ad8b);
const MARBLED: Ink = C(0xc3c0b2);
const BARE: Ink = C(0x9c9384);
const BLACK: Ink = C(0x26231f);

const OAK: Ink = C(0x7a5331);

/// Metres in a pixel of the plan.
const SCALE: f32 = 0.01859;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-2437.0, -2822.0, 230.0));

fn right_of(x: f32) -> f32 {
    (x - 245.0) * SCALE - 8.35
}

fn in_from(y: f32) -> f32 {
    2.55 - (y - 517.0) * SCALE
}

/// A place on the plan, `x` to the right and `y` toward the street, as `[u, v]`.
fn on([x, y]: [f32; 2]) -> [f32; 2] {
    [right_of(x), in_from(y)]
}

/// The same on the map.
fn at(x: f32, y: f32) -> Vec2 {
    SITE.at(right_of(x), in_from(y))
}

/// The outline of a rectangle of the plan, `[x0, y0, x1, y1]`.
fn area([x0, y0, x1, y1]: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan([right_of(x0), in_from(y1), right_of(x1), in_from(y0)]))
}

/// A block over a rectangle of the plan.
fn cube_on(s: &mut Scene, ink: Ink, [x0, y0, x1, y1]: [f32; 4], y: [f32; 2]) {
    SITE.cuboid(s, ink, [right_of(x0), right_of(x1)], y, [in_from(y1), in_from(y0)]);
}

/// A straight bar between two places, at any slope.
pub use crate::city::world::graves::beam;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
