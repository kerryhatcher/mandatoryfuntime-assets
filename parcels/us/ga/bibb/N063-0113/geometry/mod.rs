//! The Walter R. Holt House, 3776 Vineville Avenue: a Queen Anne house of about 1886, with a gable full of white arcs over a
//! room whose corner is cut off, a porch round it on fretwork brackets, and a kitchen that was once a building of its own.
//!
//! `SITE` is that of the plan of 2002 in the National Register nomination: `v` is 0 at the front wall and goes inward, and `u`
//! goes to the right along the front from the left side of the hall. Heights are above the lab's floor, 103.0 m above sea
//! level. Sources are in `docs/research/walter-holt-house.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors,
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["N063-0113"],
    address: "3776 Vineville Avenue",
    evidence: &[
        Evidence {
            what: "The walls, windows and doors of the upper floor, and the stair",
            known: Known::Measured,
            from: "Plan of August 2002 with its dimensions, in the National Register nomination",
        },
        Evidence {
            what: "Ridges, eaves, the wing behind, the porch's roof, the ground, the trees, the parking and the signals",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front and the west side with the gable, porch, brackets, shutters and colours",
            known: Known::Seen,
            from: "Colour photo of September 2014 on Wikimedia Commons, and three photos of April 2004 in the nomination",
        },
        Evidence {
            what: "The back with its porch, the east side with its bay, and the fire stair",
            known: Known::Seen,
            from: "Three photos of April 2004 by James R. Lockhart in the nomination",
        },
        Evidence {
            what: "The hall, entry, stair, both parlors, the bedroom and dining room below, and two of the rooms above",
            known: Known::Seen,
            from: "Nine photos of April 2004 by James R. Lockhart in the nomination",
        },
        Evidence {
            what: "Which rooms are next to each other on the lower floor",
            known: Known::Seen,
            from: "The nomination says that the upper floor mirrors it, and names six rooms and the corridor. Its plan is not in the file",
        },
        Evidence {
            what: "The kitchen, the rooms beside it, both baths, the other rooms above, and the colours inside",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-6041.0, 1082.0),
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

const FLOOR: f32 = 64.6;
const PORCH: f32 = 64.5;
const CEIL: f32 = 67.9;
/// The ceilings of the wing behind.
const LOW: f32 = 67.0;
/// The upper floor, and its ceilings: that of the front, and that under the low roof behind.
const UPPER: f32 = 68.3;
const HIGH: f32 = 71.2;
const BACK: f32 = 70.95;
/// The foot of the walls, inside the ground.
const FOOT: f32 = 62.6;

const SIDING: Ink = C(0xa79b89);
const LINE: Ink = C(0x82776a);
const WHITE: Ink = C(0xe6e2d3);
const SHADE: Ink = C(0xbfb9a8);
const SHUTTER: Ink = C(0x252c3a);
const SASH: Ink = C(0x5c2a2b);
const BLACK: Ink = C(0x1b1b1c);
const GILT: Ink = C(0xb08d3c);

const BRICK: Ink = C(0x8a4a3a);
const CAP: Ink = C(0x6d6c69);
const PLASTER: Ink = C(0xe4e0d4);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-6034.96, 1072.68, 183.5));

fn at(u: f32, v: f32) -> Vec2 {
    SITE.at(u, v)
}

fn area(r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan(r))
}

fn on_map(places: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(places.iter().map(|&[u, v]| at(u, v).to_array()).collect())
}

/// A block over `[u0, v0, u1, v1]`.
fn cube_on(s: &mut Scene, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]) {
    SITE.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
