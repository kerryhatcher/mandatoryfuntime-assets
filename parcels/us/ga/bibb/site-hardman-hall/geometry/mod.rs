//! Hardman Hall at Mercer University, built as the Hardeman Library in 1907 and now the home of the art department: a pale
//! stone front with columns to the quad, and a wing behind.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/mercer-quad.md`.

mod front;
mod grounds;

use std::borrow::Cow;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{self, rect, shrub},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Hardman Hall, Mercer University",
    evidence: &[
        Evidence {
            what: "Outline, parapets, ridges and low parts",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Middle of the front: columns, square piers, door, pediment, arched window, cornice, and both signs",
            known: Known::Seen,
            from: "Photo in The Macon Newsroom, 2022, Tiny Tour: Hardman Hall",
        },
        Evidence {
            what: "Ends of the front and the north end: banded stone, arched windows over square ones with pediments",
            known: Known::Seen,
            from: "Photos in Mercer's archive, about 1915 to 1935, mercer_561_4982 and mercer_561_4986",
        },
        Evidence {
            what: "Shelter of metal slats on the north-west, the drive, and the walk on the south",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights of the windows and the door, scaled from the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "South end, and the walls and windows of the wing behind",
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
    at: Vec2::new(-1230.0, 1676.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        front::draw(s);
        grounds::MODEL.draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

const STONE: Ink = C(0xcdbfa6);
const PALE: Ink = C(0xd8ccb6);
const SHADE: Ink = C(0xa99b82);
const FOOT: f32 = 38.0;

/// The front building, the part with columns, the wing behind and the low part south of it: each as its lowest x and z and
/// its highest.
const MAIN: [f32; 4] = [-1236.3, 1662.0, -1222.7, 1691.4];
const BAY: [f32; 4] = [-1222.7, 1670.7, -1220.6, 1682.9];
const WING: [f32; 4] = [-1250.2, 1668.4, -1236.3, 1685.0];
const LOW: [f32; 4] = [-1243.6, 1685.0, -1236.3, 1690.6];
const PARAPET: f32 = 51.1;
const ATTIC: f32 = 52.3;
const LOW_TOP: f32 = 44.6;

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 4] = [corners(MAIN), corners(BAY), corners(WING), corners(LOW)];

const fn block(plan: &'static [[f32; 2]], top: f32, wall: Ink) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot: FOOT,
        top,
        wall,
        look: Look::Blank,
    }
}

static BLOCKS: [Block; 4] = [
    block(&PLANS[0], PARAPET, STONE),
    block(&PLANS[1], PARAPET, STONE),
    block(&PLANS[2], PARAPET, STONE),
    block(&PLANS[3], LOW_TOP, STONE),
];
