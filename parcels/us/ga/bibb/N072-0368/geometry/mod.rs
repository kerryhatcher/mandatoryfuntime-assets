//! The Lustron House, 3498 McKenzie Drive: a house of about 1949 that was made in a factory in Ohio, all of steel with a
//! coat of porcelain enamel. It is the Newport model with two bedrooms, 31 by 23 feet, on a slab of concrete.
//!
//! In `SITE`, `u` runs along the front, from the left as seen from the street, and `v` in from it, both from the corner of
//! the walls by the drive. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/lustron-house.md`.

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
            runs::{self},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["N072-0368"],
    address: "3498 McKenzie Drive",
    evidence: &[
        Evidence {
            what: "The size of the house and of its rooms, and how they connect",
            known: Known::Measured,
            from: "The National Register nominations of 1996 for this house and for the Lustron houses in Georgia, with the maker's floor plan of the Newport model with two bedrooms",
        },
        Evidence {
            what: "Where it stands, its ridge and eaves, the chimney, the roofs of the addition and the carport, the ground and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The front and the left side: panels, windows, door, awning, porch, steps, railings and plants",
            known: Known::Seen,
            from: "A photo on Wikimedia Commons and the photo of the nomination, about 1995; scaled by the panels, which are two feet square",
        },
        Evidence {
            what: "The enamelled panels, doors, closets, bath and colours inside",
            known: Known::Seen,
            from: "The nomination describes them in words; there is no picture of these rooms",
        },
        Evidence {
            what: "Where the windows of the right side and the back are along the wall",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The furniture, and where the kitchen's things stand since its wall was taken out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside, back and door of the addition, and the walls of the carport and its storage room",
            known: Known::Guess,
            from: "",
        },
    ],
    also: &[Vec2::new(-4803.8, 2028.0)],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-4810.0, 2017.5),
    open_ground: false,

    cellars: Vec::new,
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

/// The slab, which is the floor of the house and the addition, and that of the carport.
const FLOOR: f32 = 42.6;
const YARD: f32 = 42.74;
/// Under the walls.
const FOOT: f32 = 41.4;
/// The ceilings are eight feet high, and the eaves are at the same height.
const SOFFIT: f32 = FLOOR + 2.44;
/// A panel is two feet wide.
const PANEL: f32 = 0.61;

const HOUSE: [f32; 4] = [0.0, 0.0, 9.45, 7.01];
const ADDITION: [f32; 4] = [0.0, 7.01, 4.66, 10.9];
const STORE: [f32; 4] = [4.4, 12.2, 6.95, 19.6];

const GREY: Ink = C(0x8f908b);
const WHITE: Ink = C(0xd9d9cf);
const GABLE: Ink = C(0xb7b9b2);
const JOINT: Ink = C(0x5f625f);
/// The panels inside, and the lines between them.
const WALLS: Ink = C(0xbfc0bb);
const LINE: Ink = C(0x9a9c98);
const TAN: Ink = C(0xc9b28e);
const TAN_LINE: Ink = C(0xa28f70);
const IRON_BLACK: Ink = C(0x1d1f20);
const PALE: Ink = C(0xe6e5df);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-4807.64, 2012.42, 152.0));

fn area(r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan(r))
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
