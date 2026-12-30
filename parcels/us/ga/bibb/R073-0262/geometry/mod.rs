//! The Dempsey, 523 Cherry Street: a hotel of nine storeys opened in 1913, now apartments. Pale brick over a stone base,
//! with bay windows in tiers on both streets.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level; the sidewalk here is about 1.6 m below it. It can't be walked into. Sources are in
//! `docs/research/hotel-dempsey.md`.

mod fronts;
mod street;

use std::borrow::Cow;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look, Rows},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0262"],
    address: "523 Cherry St",
    evidence: &[
        Evidence {
            what: "Outline, courtyard, and the height of every roof and parapet",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Both fronts near the corner: nine storeys, bay windows, pairs and narrow windows, belts, dentils and stone base",
            known: Known::Seen,
            from: "Photo of the corner on Wikimedia Commons, Dempsey Apartments.jpg",
        },
        Evidence {
            what: "Marquee and awning on Cherry Street, and the canopy on Third Street",
            known: Known::Seen,
            from: "County aerial photo of 2025. Only their tops can be seen",
        },
        Evidence {
            what: "Third Street front north of the ninth window from the corner",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Doors and shop windows, which trees and awnings hide in the photo",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walls to the courtyard, the alley and the west",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(150.0, 128.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, M(Mat::Roof));
        fronts::draw(s);
        street::draw(s);
    },
    ground: |_: &mut Scene, _: IVec2| {},
};

const BRICK: Ink = C(0xc4aa78);
const PLAIN: Ink = C(0xb39a70);
const STONE: Ink = C(0xcdc3ae);
const CREAM: Ink = C(0xded5c0);
const FRAME: Ink = C(0x23332f);
const FOOT: f32 = -2.6;
const ROOF: f32 = 33.75;
const PARAPET: f32 = 35.3;
/// The parapet of the lower north end on Third Street.
const NORTH_PARAPET: f32 = 32.8;

/// The lines of the two fronts.
const CHERRY: f32 = 130.3;
const THIRD: f32 = 168.9;
const WEST: f32 = 129.4;
/// Where the high part on Third Street ends, and where the building does.
const STEP: f32 = 81.8;
const ALLEY: f32 = 66.6;

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 17] = [
    corners([WEST, 122.6, THIRD, CHERRY]),
    corners([155.0, STEP, THIRD, 122.6]),
    corners([134.3, 97.5, 147.0, 122.6]),
    corners([147.0, 114.0, 155.0, 122.6]),
    corners([157.0, ALLEY, THIRD, STEP]),
    corners([105.7, ALLEY, 157.0, 76.0]),
    corners([117.0, ALLEY + 0.3, 126.5, 75.7]),
    corners([148.5, ALLEY + 0.3, 157.4, 75.7]),
    corners([149.5, 115.0, 160.5, 125.0]),
    corners([161.5, 93.5, 165.0, 97.0]),
    corners([130.5, 97.5, 134.3, 107.0]),
    corners([WEST, 76.0, 147.0, 97.5]),
    corners([147.0, 76.0, 155.0, 114.0]),
    corners([155.0, 76.0, 157.0, STEP]),
    corners([108.1, 76.0, WEST, 85.9]),
    corners([WEST, 107.0, 134.3, 122.6]),
    corners([WEST, 97.5, 130.5, 107.0]),
];

const fn block(plan: &'static [[f32; 2]], foot: f32, top: f32, wall: Ink, look: Look) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot,
        top,
        wall,
        look,
    }
}

/// The plain windows of the walls behind.
const fn rows(first: f32, every: f32) -> Look {
    Look::Rows(Rows {
        first: first - FOOT,
        storey: fronts::STOREY,
        wide: 1.0,
        high: 1.75,
        every,
        frame: CREAM,
        ledge: None,
    })
}

static BLOCKS: [Block; 17] = [
    block(&PLANS[0], FOOT, ROOF, BRICK, Look::Blank),
    block(&PLANS[1], FOOT, ROOF, BRICK, Look::Blank),
    block(&PLANS[2], FOOT, ROOF, PLAIN, rows(10.7, 3.1)),
    block(&PLANS[3], FOOT, ROOF, PLAIN, rows(10.7, 2.8)),
    block(&PLANS[4], FOOT, NORTH_PARAPET - 0.6, BRICK, Look::Blank),
    block(&PLANS[5], FOOT, NORTH_PARAPET - 0.95, PLAIN, rows(3.95, 4.2)),
    block(&PLANS[6], 31.0, 36.7, PLAIN, Look::Blank),
    block(&PLANS[7], 31.0, 36.7, PLAIN, Look::Blank),
    block(&PLANS[8], 33.0, 37.2, PLAIN, Look::Blank),
    block(&PLANS[9], 33.0, 37.2, PLAIN, Look::Blank),
    block(&PLANS[10], FOOT, 38.5, PLAIN, Look::Blank),
    block(&PLANS[11], FOOT, 8.4, PLAIN, Look::Blank),
    block(&PLANS[12], FOOT, 4.2, PLAIN, Look::Blank),
    block(&PLANS[13], FOOT, 4.2, PLAIN, Look::Blank),
    block(&PLANS[14], FOOT, 8.3, PLAIN, Look::Blank),
    block(&PLANS[15], FOOT, 8.6, PLAIN, Look::Blank),
    block(&PLANS[16], FOOT, 8.6, PLAIN, Look::Blank),
];
