//! The Solomon-Smith-Martin House, 2619 Vineville Avenue: a white farmhouse of about 1823, two storeys high and one room deep,
//! with a porch of five low pointed arches, a lower wing behind under a steep roof, and magnolias before it on its bank.
//!
//! `SITE` has the porch's front left corner near `[0.5, -1]`: `u` goes to the right along the front, and `v` inward. Heights are
//! above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/solomon-smith-martin-house.md`.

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
    numbers: &["O072-0132"],
    address: "2619 Vineville Avenue",
    evidence: &[
        Evidence {
            what: "Outlines, ridges, eaves and chimneys of the house and the building behind it, the bank, the ground and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "The front with its porch, arches, railings, windows, shutters, red door and concrete steps",
            known: Known::Seen,
            from: "Two colour photos on Wikimedia Commons, and four of March 1971 in the National Register nomination",
        },
        Evidence {
            what: "The west side and the back with their chimneys, windows, dormers and gables",
            known: Known::Seen,
            from: "Two photos of March 1971 by John J. McKay, Jr. The back has a new door and steps since",
        },
        Evidence {
            what: "The hall with its stair, wallpaper and arch, the parlor with the wide door to the room behind it, and the upper hall with its rail",
            known: Known::Seen,
            from: "Three photos of March 1971 by John J. McKay, Jr.",
        },
        Evidence {
            what: "A hall with two rooms on each side, and walls and ceilings of wide boards",
            known: Known::Seen,
            from: "The National Register nomination of 1971 says so",
        },
        Evidence {
            what: "The rooms at the back, those under the roof, the upper bedrooms, and the inside of every room but the parlor and the halls",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The east side of the house, and all sides of the building behind it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-3203.2, 1106.2)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-3206.0, 1125.0),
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

const FLOOR: f32 = 54.75;
const PORCH: f32 = 54.65;
const CEIL: f32 = 57.75;
/// The upper floor, and its ceiling.
const UPPER: f32 = 58.1;
const HIGH: f32 = 61.15;
/// The foot of the walls, inside the ground.
const FOOT: f32 = 52.2;

const SIDING: Ink = C(0xe4e4df);
const LINE: Ink = C(0xb3b5b2);
const WHITE: Ink = C(0xe9e8e2);
const SHADE: Ink = C(0xc2c1b8);
const SHUTTER: Ink = C(0x2a2f3f);
const BLACK: Ink = C(0x1b1b1c);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-3207.0, 1137.9, -33.7));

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
