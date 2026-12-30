//! 1067 Washington Avenue: a cottage of about 1880 in grey boards, with a gable over a full porch, and all its rooms.
//!
//! Its own axes have `u` to the east along the street, from the western corner of the front wall, and `v` in from there to
//! the north. Heights are above the lab's floor, 103.0 m above sea level. The furniture is plain and made up: nothing of
//! those who live or lived here is shown. Sources are in `docs/research/washington-ave-1067.md`.

pub mod outside;
pub mod rooms;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{facade::*, house::Site, kit::Model, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0309"],
    address: "1067 Washington Ave",
    evidence: &[
        Evidence {
            what: "Outline, roofs, porch, walk and the slope of the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: boards, gable, porch with its posts, windows, door",
            known: Known::Seen,
            from: "Photos of the listing MLS 10833515, 2026",
        },
        Evidence {
            what: "Rooms: floors, colours, stair, shelves, kitchen, baths, sloping ceilings",
            known: Known::Seen,
            from: "Photos of the listing MLS 10833515, 2026",
        },
        Evidence {
            what: "Table and chairs and the lights on the porch, bins at the road",
            known: Known::Seen,
            from: "The same photos, and the county aerial photo of 2025",
        },
        Evidence {
            what: "The plan: how the rooms lie next to one another, and their sizes. No drawing was found. The furniture is like that of the photos only in kind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sides and back, which no photo shows. The cellar is left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-755.5, 409.0),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || {
        vec![
            (SITE.plan([-0.3, -0.3, WIDE + 0.3, BODY]), RIDGE),
            (SITE.plan([-0.3, BODY, WIDE + 0.3, REAR + 0.3]), 34.9),
            (SITE.plan([-0.3, PORCH - 0.3, WIDE + 0.3, 0.0]), 34.5),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &SITE.plan([0.1, -6.6, WIDE - 0.1, PORCH - 0.2]), 1);
        s.lay(
            tile,
            Mat::RedPaver,
            &SITE.plan([DOOR - 0.65, -6.8, DOOR + 0.65, PORCH - 0.2]),
            2,
        );
    },
};

const WIDE: f32 = 7.8;
/// Where the part under the gable ends, and the lower part behind it.
const BODY: f32 = 9.4;
const REAR: f32 = 11.7;
const PORCH: f32 = -2.0;
const FOOT: f32 = 26.6;
const RIDGE: f32 = 38.9;
const MIDDLE: f32 = WIDE / 2.0;
/// How steep the roof is, and how far it reaches past the walls.
const PITCH: f32 = 0.78;
const OVER: f32 = 0.35;
const STOOP: f32 = 31.16;
const FLOOR: f32 = 31.3;

const THICK: f32 = 0.15;
/// The middle of the front door.
const DOOR: f32 = 5.75;
const FRONTS: [f32; 2] = [1.55, 3.6];

/// The underside of the roof at a place across the house.
fn slope(u: f32) -> f32 {
    RIDGE - 0.16 - PITCH * (u - MIDDLE).abs()
}

static SITE: LazyLock<Site> = LazyLock::new(|| {
    let a = Site::new(-756.9, 417.0, -16.0);
    let p = a.at(0.15, 2.0);
    Site::new(p.x, p.y, -16.0)
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});

const BOARDS: Ink = C(0xb3b3b4);
const LINE: Ink = C(0x8f9092);
const TRIM: Ink = C(0xe9e5d6);
const SHINGLE: Ink = C(0x3b3a3c);
const GLASS: Ink = C(0x4c5963);
const DARK: Ink = C(0x3b2028);
