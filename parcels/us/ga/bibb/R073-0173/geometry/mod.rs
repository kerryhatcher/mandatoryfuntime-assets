//! The old Post Office and Federal Building at 475 Mulberry Street, now the William Augustus Bootle Federal Building and
//! United States Courthouse: white marble of 1908 with a pediment on paired columns, and a wing across the back.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. It can't be walked into. Sources are in `docs/research/bootle-federal-building.md`.

mod front;
pub mod grounds;
mod roof;

mod walls;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{self, post_plan, rect},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0173"],
    address: "475 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline, cornice, roof, light court, house on the roof, and loading dock",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, west side, and the south side of the back wing",
            known: Known::Seen,
            from: "Four photos on Wikimedia Commons, William Augustus Bootle Federal Building",
        },
        Evidence {
            what: "Marble in front and at the sides, cream glazed brick behind",
            known: Known::Seen,
            from: "General Services Administration, page on the building",
        },
        Evidence {
            what: "East side, back, light court, and the doors of the loading dock",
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
    at: Vec2::new(255.6, -88.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);
        front::draw(s);
        roof::draw(s);
        grounds::draw(s);
        MODEL.draw(s);
    },
    ground: grounds::ground,
};

const MARBLE: Ink = C(0xe2e0d9);
const VEIN: Ink = C(0xcfcec8);
const JOINT: Ink = C(0xb3b1aa);
const GRANITE: Ink = C(0xbab6ad);
const CREAM: Ink = C(0xd9cfb4);
const BRONZE: Ink = C(0x6d6353);
const TILE: Ink = C(0xa3523a);
const BLACK: Ink = C(0x26272a);
const FOOT: f32 = -4.6;

/// The walls: the main part, and the wing across the back.
const WEST: f32 = 239.2;
const EAST: f32 = 272.0;
const SOUTH: f32 = -76.8;
const BEND: f32 = -102.4;
const WING_WEST: f32 = 227.0;
const WING_EAST: f32 = 283.8;
const NORTH: f32 = -117.0;
const MIDDLE: f32 = 255.6;
/// The part with the columns: half its width, and its front.
const HALF: f32 = 9.7;
const PORTICO: f32 = -75.0;
const DOCK: [f32; 4] = [EAST, -101.9, 286.6, -96.4];
const COURT: [f32; 4] = [250.6, BEND, 264.2, -92.8];

/// The floor at the doors, the belt over the first floor, and the top of the cornice.
const SILL: f32 = -0.95;
const BELT: f32 = 3.8;
const TOP: f32 = 15.2;
const DECK: f32 = 18.85;
const SIDE_DOOR: f32 = -89.6;

/// The corners of the building, each moved `d` metres in.
fn inset(d: f32) -> [[f32; 2]; 8] {
    let (w, e, s, j) = (WEST + d, EAST - d, SOUTH - d, BEND - d);
    let (ww, we, n) = (WING_WEST + d, WING_EAST - d, NORTH + d);
    [[w, s], [e, s], [e, j], [we, j], [we, n], [ww, n], [ww, j], [w, j]]
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: [f32; 4], foot: f32, top: f32, wall: Ink| Block {
        plan: Cow::Owned(rect(plan)),
        foot,
        top,
        wall,
        look: Look::Blank,
    };
    let d = 4.0;
    vec![
        block([WEST, BEND, EAST, SOUTH], FOOT, TOP, MARBLE),
        block([WING_WEST, NORTH, WING_EAST, BEND], FOOT, TOP, MARBLE),
        block([MIDDLE - HALF, SOUTH, MIDDLE + HALF, PORTICO], FOOT, BELT + 0.4, MARBLE),
        block(DOCK, FOOT, 2.2, CREAM),
        // Under the tiles, so that the roof shows from far away.
        block([WEST + d, BEND - d, EAST - d, SOUTH - d], TOP, DECK - 0.1, MARBLE),
        block(
            [WING_WEST + d, NORTH + d, WING_EAST - d, BEND - d],
            TOP,
            DECK - 0.1,
            MARBLE,
        ),
    ]
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    grounds::stairs(&mut m);
    m.sign(
        "William Augustus Bootle Federal Building and U.S. Courthouse",
        Mat::Metal,
        vec2(MIDDLE, PORTICO + 0.03),
        13.72,
        Vec2::Y,
        0.036,
    );
    m
});

/// A side of the building: `u` is x on the south, z on the west, and both backwards on the north and east.
fn south(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::Z)
}
fn west(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::NEG_X)
}
fn east(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::X)
}

/// Balusters under a rail.
fn balusters(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [low, high]: [f32; 2], d: f32) {
    let count = ((u1 - u0) / 0.3).round().max(1.0) as usize;
    let step = (u1 - u0) / count as f32;
    let third = (high - low) / 3.0;
    for i in 0..count {
        let u = u0 + (i as f32 + 0.5) * step;
        slab(s, MARBLE, f, [u - 0.05, u + 0.05], [low, high], [d - 0.05, d + 0.05]);
        slab(
            s,
            MARBLE,
            f,
            [u - 0.09, u + 0.09],
            [low + third * 0.4, low + third * 1.5],
            [d - 0.09, d + 0.09],
        );
    }
}
