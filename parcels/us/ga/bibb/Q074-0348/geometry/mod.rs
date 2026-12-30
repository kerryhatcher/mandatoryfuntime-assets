//! The Green-Poe House, 843 Poplar Street: a pink brick house of about 1840 with an iron balcony across its whole front.
//!
//! The house is square to the map. Heights are above the lab's floor, 103.0 m above sea level. Its two main floors can be
//! walked into; the floor below them is closed. Sources are in `docs/research/green-poe-house.md`.

mod iron;
mod portico;
mod roof;
mod rooms;

mod walls;

use std::{borrow::Cow, sync::LazyLock};

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{rect, steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0348"],
    address: "843 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, eaves, roof, chimneys, balcony and the deck behind",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Front, portico, ironwork, east side and colours",
            known: Known::Seen,
            from: "Three photos on Wikimedia Commons",
        },
        Evidence {
            what: "Sizes of windows, doors, columns and trim",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "West side: two windows upstairs towards the front, one downstairs behind them, the pipe at the corner. No shutters there or on the front window beside it",
            known: Known::Seen,
            from: "The owner's photo IMG_7505 of 28 December 2026. Places worked out from the corners of the house, to about 0.3 m",
        },
        Evidence {
            what: "Small windows of the basement in the west, its door and window in the front, the second pipe, and the vents in the foot of the portico",
            known: Known::Seen,
            from: "Historic American Buildings Survey GA-139, photos of 1936. Whether they are there today is not known",
        },
        Evidence {
            what: "Left out: the door to the basement in the west and a second, lower chimney, which only the photos of 1936 show. The ground there is now too high for that door",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rest of the west side, the back, and the look of the deck behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Inside: a hall with an arch and a curved stair, and two rooms on each side on both floors; frames of the doors",
            known: Known::Seen,
            from: "National Register nomination 71000256, with photos of the hall and of a door, March 1971",
        },
        Evidence {
            what: "Sizes of the rooms, the turn of the stair, where the doors and fireplaces are, and the furniture. A small third room on the western side is left out, and so is the floor below",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-400.0, 291.0),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || vec![(rect([WEST, BACK, EAST, FRONT]), EAVES)],

    contents: |s| {
        campus::draw_walls(s, &BLOCKS);
        walls::draw(s);

        portico::draw(s);
        roof::draw(s);
        for [x, z, r] in BUSHES {
            s.mat(Mat::DarkLeaf)
                .tuft(up(Vec2::new(x, z), r * 0.6), Vec3::new(r, r * 0.95, r));
        }
        MODEL.draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Lawn, &rect([-409.5, 298.0, -391.0, 304.6]), 1);
        s.lay(tile, Mat::RedPaver, &rect(WALK), 2);
    },
};

const PINK: Ink = C(0xdcabb3);
const CREAM: Ink = C(0xe2ddcd);
const SHADE: Ink = C(0xcac5b4);
const GREEN: Ink = C(0x2c5a48);
const BRICK: Ink = C(0x8b4a38);

const FOOT: f32 = 18.8;
const FLOOR: f32 = 22.6;
const EAVES: f32 = 30.4;
/// The floor of the balcony.
const UPPER: f32 = 26.75;
const WEST: f32 = -408.05;
const EAST: f32 = -391.85;
const BACK: f32 = 285.1;
const FRONT: f32 = 297.9;
const MIDDLE: f32 = -399.85;
const PORCH: [f32; 4] = [MIDDLE - 1.98, FRONT, MIDDLE + 1.98, 300.65];
const DECK: [f32; 4] = [-397.2, 281.0, -391.9, BACK];
const WALK: [f32; 4] = [MIDDLE - 0.9, 302.3, MIDDLE + 0.9, 305.4];
const BUSHES: [[f32; 3]; 8] = [
    [-403.9, 300.9, 0.85],
    [-402.75, 301.0, 0.75],
    [-397.0, 301.2, 0.85],
    [-395.8, 301.1, 0.8],
    [-394.4, 301.1, 0.9],
    [-393.0, 301.0, 0.8],
    [-407.0, 300.8, 0.8],
    [-408.4, 300.6, 0.7],
];

/// Its `u` is `x`.
fn south(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), Vec3::Z)
}
/// Its `u` is `-x`.
fn north(z: f32) -> Face {
    Face::new(Vec3::new(0.0, 0.0, z), -Vec3::Z)
}
/// Its `u` is `-z`.
fn east(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), Vec3::X)
}
/// Its `u` is `z`.
fn west(x: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, 0.0), -Vec3::X)
}

/// The floor below, which is closed, and the outer walls over it.
static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let block = |plan: [f32; 4], foot: f32, top: f32| Block {
        plan: Cow::Owned(rect(plan)),
        foot,
        top,
        wall: PINK,
        look: Look::Blank,
    };
    let low = block([WEST, BACK, EAST, FRONT], FOOT, FLOOR - 0.15);
    std::iter::once(low)
        .chain(rooms::outer().map(|plan| block(plan, FLOOR - 0.2, EAVES - 0.1)))
        .collect()
});

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(rect(PORCH), FLOOR, 0.12, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::Rose, rect(PORCH), FOOT, FLOOR - 0.12);
    let foot = Vec2::new(MIDDLE, portico::STEPS);
    steps(
        &mut m,
        foot,
        Vec2::new(MIDDLE, PORCH[3]),
        1.7,
        [map::ground(foot), FLOOR],
        Mat::Concrete,
    );

    m.sign("843", Mat::Charcoal, Vec2::new(MIDDLE, 300.83), 26.32, Vec2::Y, 0.03);
    m
});
