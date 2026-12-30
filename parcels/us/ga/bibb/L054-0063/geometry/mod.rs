//! The James and Olive Porter House, 231 Tucker Road: a country house of 1928 in the French manner, moved here in 2013.
//! Two wings meet at a round tower. The one behind the tower was the owners': one big room under trusses, with a stone
//! fireplace. The long one had a flat of its own for the tenants, with a porch, a living room, a dining room, a kitchen
//! and two bedrooms. No door joins the two inside.
//!
//! `SITE` has `u` to the right along the front, as seen from Tucker Road, and `v` in from it. The owners' wing stands
//! askew and has its own frame, `WING`: `u` along its side from the far end to the tower, and `v` in from that side.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/porter-house.md`.

mod grounds;
mod inside;
mod plan;
mod roofs;

mod tower;
mod walls;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, brickwork},
            house::Site,
            kit::{Model, wound},
            outdoors::{self},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["L054-0063"],
    address: "231 Tucker Road",
    evidence: &[
        Evidence {
            what: "The ridges, eaves and hips of the roof, the cone of the tower, the chimneys, the ground, the paths and where the trees stand",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Every room, wall, door, window, fireplace and fixture, and how the rooms connect",
            known: Known::Measured,
            from: "Floor plan by Dunwody/Beeland Architects of 2015 in the National Register nomination of 2018, scaled to the lidar, to about 0.3 m",
        },
        Evidence {
            what: "The outside on every side, and the looks of every room: brick, timber, tiles, windows, doors, trusses, fireplaces, cupboards and lamps",
            known: Known::Seen,
            from: "The 39 photos of the National Register nomination, 2018 to 2019; heights scaled from the measured ones, to about 0.15 m",
        },
        Evidence {
            what: "What is behind the doors of the cupboards and in the storage room, and which stones and tiles have which colour",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms are bare, as in the photos. How they are furnished today was not found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-8709.0, 1504.0),
    open_ground: false,

    cellars: || plan::floors().into_iter().map(|f| (f.plan, f.y)).collect(),
    doors: || plan::doors().into_iter().chain(tower::doors()).collect(),

    tops: || plan::blocks().into_iter().map(|(plan, _, top)| (plan, top)).collect(),

    contents: |s| {
        MODEL.draw(s);
        plan::draw(s);
        tower::draw(s);
        roofs::draw(s);

        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

/// Under the walls; the floor of every room; the ceilings; and the tops of the walls inside.
const FOOT: f32 = 38.2;
const FLOOR: f32 = 39.95;

const HEAD: f32 = 43.0;
/// The top of a door, and the foot and top of a window.
const DOOR: f32 = FLOOR + 2.08;
const SILL: f32 = FLOOR + 0.85;
const LINTEL: f32 = FLOOR + 2.15;
/// The beams on the posts of the porches, and their ceilings.
const BEAM: [f32; 2] = [FLOOR + 2.4, FLOOR + 2.66];

/// Brick that was whitewashed long ago, with the bricks that show through.
const WASHED: Ink = C(0xb8a698);
const BRICKS: [Ink; 4] = [C(0x9c7060), C(0xcdc3b8), C(0xa58878), C(0x8a6151)];
const RED: Ink = C(0x8f4f3b);
const RED_CLAY: Ink = C(0xa5623f);
const TIMBER: Ink = C(0x4b382d);
const DARK: Ink = C(0x35241b);
const RENDER: Ink = C(0xa9a69c);
/// In the tenants' flat, and in the owners' rooms.
const GREIGE: Ink = C(0xa79f90);
const WHITE: Ink = C(0xe6e1d6);
const TAN: Ink = C(0xb3a386);
const CHALK: Ink = C(0xd9d3c4);

const GLASS: Ink = M(Mat::ClearGlass);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-8703.0, 1515.0, -90.0));
static WING: LazyLock<Site> = LazyLock::new(|| {
    let at = SITE.at(-4.21, 13.0);
    Site::new(at.x, at.y, -30.0)
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for f in plan::floors() {
        m.floor(f.plan, f.y, 0.3, f.mat, Mat::Concrete);
    }
    plan::build(&mut m);
    tower::build(&mut m);

    grounds::build(&mut m);
    m
});
