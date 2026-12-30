//! The Bear's Den, 1191 Oglethorpe Street: a home-cooking restaurant since 1989, in a low clapboard building with
//! metal roofs and an eight-sided room at its corner.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The front faces `+z`. Sources are in `docs/research/bears-den.md`.

mod inside;
mod walls;

mod yard;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            kit::Model,
            masonry::mass,
            outdoors::{self, rect},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "1191 Oglethorpe Street",
    evidence: &[
        Evidence {
            what: "Outline, ridges and eaves of every roof, and the levels of the terrace, the ramp and the yard",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Entrance gable with its round vent, bottle-cap sign, glass doors and lanterns",
            known: Known::Seen,
            from: "Visitor's photo on wanderlog.com",
        },
        Evidence {
            what: "Clapboards, white trim, windows of the front and the eight-sided room, benches, iron fence, ramp, hedge and the take-out sign",
            known: Known::Seen,
            from: "Photo on exploregeorgia.org",
        },
        Evidence {
            what: "Screen fence, kitchen roof and the lot at the back",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights of windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "West, north and east walls: which windows and doors they have",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside: which rooms there are, a serving room, a dining room built first, a deck in front that was closed in about five years later, and a separate take-out shop with a wall between; one washroom and one drinks machine",
            known: Known::Seen,
            from: "The founder's account of March 2009, faculty.mercer.edu (Southern Foodways)",
        },
        Evidence {
            what: "Dining room: yellow walls, pale tiles, black chairs and booths, drinks counter under a window to the next room with a doorway on its left, sound panels, fans, pictures, white posts to the closed-in deck",
            known: Known::Seen,
            from: "Visitors' photos on restaurantguru.com",
        },
        Evidence {
            what: "Serving room: black and white stripes, six menu boards, steel cafeteria line",
            known: Known::Seen,
            from: "Photos on the Mercer page, 2009; it may look different now",
        },
        Evidence {
            what: "Where each inside wall stands, the kitchen, the washroom, the inside of the shop, and the number of tables",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-840.0, 1238.0),
    open_ground: false,

    cellars: Vec::new,
    doors: inside::doors,

    tops: || masses().into_iter().map(|m| (m.0, m.2)).collect(),

    contents: |s| {
        MODEL.draw(s);
        walls::draw(s);

        yard::draw(s);
    },
    ground: yard::paint,
};

const SIDING: Ink = C(0xcfc2a4);
const SHADOW: Ink = C(0xa89c80);
const WHITE: Ink = C(0xeeede8);
const TIN: Ink = C(0xb9a690);
const SEAMS: Ink = C(0x9d8b77);
const FOOT: f32 = 25.0;
/// The floor inside, level with the terrace at the door.
const FLOOR: f32 = 27.75;

/// The dining room, under one long roof with its ridge along z.
const MAIN: [f32; 4] = [-847.9, 1230.2, -831.4, 1243.0];
const MAIN_RIDGE: f32 = -841.8;
const MAIN_ROOF: [f32; 2] = [30.6, 32.5];
/// The entrance, under a gable towards the street.
const ENTRY: [f32; 4] = [-846.2, 1243.0, -843.3, 1246.6];
const ENTRY_ROOF: [f32; 2] = [31.2, 32.4];
/// The low room between the entrance and the corner.
const LOW: [f32; 4] = [-843.3, 1243.0, -837.5, 1246.1];
const LOW_ROOF: [f32; 2] = [30.6, 31.3];
/// The room at the corner: a square with its corners cut off, by this much.
const CORNER: [f32; 4] = [-837.5, 1242.3, -831.6, 1247.8];
const CUT: f32 = 1.35;
const CORNER_ROOF: [f32; 2] = [31.4, 33.2];
const KITCHEN: [f32; 4] = [-847.1, 1224.3, -842.1, 1230.2];
const LEAN_TO: [f32; 4] = [-836.3, 1227.8, -831.4, 1230.2];

fn corner_room() -> Vec<[f32; 2]> {
    cut_corners(CORNER, CUT)
}

fn cut_corners([x0, z0, x1, z1]: [f32; 4], c: f32) -> Vec<[f32; 2]> {
    vec![
        [x0, z0 + c],
        [x0, z1 - c],
        [x0 + c, z1],
        [x1 - c, z1],
        [x1, z1 - c],
        [x1, z0 + c],
        [x1 - c, z0],
        [x0 + c, z0],
    ]
}

/// Each part, with its highest point.
fn masses() -> [(Vec<[f32; 2]>, f32, f32); 6] {
    [
        (rect(MAIN), FOOT, MAIN_ROOF[1]),
        (rect(ENTRY), FOOT, ENTRY_ROOF[1]),
        (rect(LOW), FOOT, LOW_ROOF[1]),
        (corner_room(), FOOT, CORNER_ROOF[1]),
        (rect(KITCHEN), FOOT, 30.4),
        (rect(LEAN_TO), FOOT, 30.2),
    ]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    yard::build(&mut m);

    m
});
