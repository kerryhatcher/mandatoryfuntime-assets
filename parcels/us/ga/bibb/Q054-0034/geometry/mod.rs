//! The Joseph and Mary Jane League House, 1849 Waverland Drive: a contemporary ranch house of 1950 by Jean League Newton. It has
//! two low wings side by side with a kitchen and dining room between them, which leaves a court on both sides, and glass
//! walls to the southern one.
//!
//! `SITE` has `u` to the right along the front, from the carport to the living room, and `v` inward. Places are `[u, v]`.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/joseph-league-house.md`.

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
            outdoors::{self},
            parcel::*,
            runs::{self, Dice},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q054-0034"],
    address: "1849 Waverland Drive",
    evidence: &[
        Evidence {
            what: "Where the house stands, its ridges, eaves and chimney, the ground, the drive and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "The rooms, walls, doors, windows and built-in cupboards, and how the rooms connect",
            known: Known::Measured,
            from: "The floor plan in the National Register nomination of 2008, which is not to scale, fitted to the lidar, to about 0.4 m",
        },
        Evidence {
            what: "The front, the court, the carport and the dining room with its view of the living room",
            known: Known::Seen,
            from: "Slides of the Georgia Historic Preservation Division with photos of about 2007 and pages of Progressive Architecture, and a photo on Wikimedia Commons of 2015",
        },
        Evidence {
            what: "What the walls, floors and ceilings of the other rooms are made of",
            known: Known::Seen,
            from: "The description in the nomination, of 2003 to 2008",
        },
        Evidence {
            what: "The furniture of the living room, the kitchen and the bedrooms, and the colours of the bedrooms and baths",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back and the north side, but for their doors and windows, which are on the plan",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The looks of the workshop, but for its colour and openings, its inside, and where the shed behind it stands",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2538.7, -3037.3)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-2553.0, -3010.3),
    open_ground: false,

    cellars: Vec::new,
    doors: || {
        plan::runs()
            .iter()
            .flat_map(runs::Run::doors)
            .chain(grounds::doors())
            .collect()
    },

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
pub use roofs::{Cover, shingles};

/// The floor, which is one slab, and that of the porch and the carport a step under it.
const FLOOR: f32 = 39.6;
const PORCH: f32 = 39.55;
/// The flat ceilings of the kitchen, the dining room, the hall and the baths.
const FLAT: f32 = 41.98;

const BOARD: Ink = C(0x4d3a30);
const TRIM: Ink = C(0x3f2f27);
const FASCIA: Ink = C(0x9c8056);
const SOFFIT: Ink = C(0x8d8343);
const BRICK: Ink = C(0xc3b08c);
const PLASTER: Ink = C(0xd9d2bd);
const OLIVE: Ink = C(0x9a8f52);
const WHITE: Ink = C(0xe0ddd2);
const BLACK: Ink = C(0x211f1e);
const STEEL: Ink = C(0xaeb1b2);
const WOOD: Ink = C(0x7d5836);
const TILE: Ink = C(0xb9c4bd);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-2555.3, -3009.3, 30.1));

fn at(u: f32, v: f32) -> Vec2 {
    SITE.at(u, v)
}

fn area(r: [f32; 4]) -> Vec<[f32; 2]> {
    wound(SITE.plan(r))
}

/// A block over `[u0, v0, u1, v1]`.
fn cube_on(s: &mut Scene, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]) {
    SITE.cuboid(s, ink, [u0, u1], y, [v0, v1]);
}

/// The top of the roof over a place of the front wing and of the back wing.
fn front_roof(v: f32) -> f32 {
    43.0 - 0.297 * (v + 3.1).abs()
}
fn back_roof(v: f32) -> f32 {
    43.1 - 0.29 * (v - 5.2).abs()
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    plan::build(&mut m);

    grounds::build(&mut m);
    m
});
