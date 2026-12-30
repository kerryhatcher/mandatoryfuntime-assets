//! Hutchings Funeral Home, 536 New Street: a brick building of plain blocks with dark metal bands round their roofs. A tall
//! block on the street, one behind it, a low canopy over the entrance, and the chapel beside it behind a raised terrace.
//!
//! Its own axes have `u` to the south along New Street and `v` in from the front of the tall block to the east. Heights are
//! above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/hutchings-funeral-home.md`.

mod grounds;
mod outside;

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
            kit::Model,
            outdoors,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0482"],
    address: "536 New St",
    evidence: &[
        Evidence {
            what: "Plan of the blocks, the canopy, the terrace, the porch and the covered walk, and the heights of their roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front and the south side: brick, metal bands, gold panels, doors, windows, lanterns, terrace wall with its slots, steps and planter",
            known: Known::Seen,
            from: "A photo without a date on the funeral home's own site, hutchingsservice.com; sizes scaled from the measured heights, to about 0.4 m",
        },
        Evidence {
            what: "The car park, brick wall, slab, fence, tree, air conditioners, sign and parked cars",
            known: Known::Measured,
            from: "Traced over the county aerial photo of 2025; heights of the wall and the tree from the lidar survey",
        },
        Evidence {
            what: "The hedge of the old photo is left out: the aerial photo of 2025 shows only grass there",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The north side and the back, the posts of the porch and the walk, the stair to the basement, and what the fence is made of",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Nothing of the inside is modelled, as no picture or plan of it was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-310.0, 398.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        BLOCKS
            .iter()
            .map(|b| (SITE.plan(b.plan), b.front))
            .chain([
                (SITE.plan(CANOPY), CANOPY_TOP),
                (SITE.plan(PORCH), PORCH_TOP),
                (SITE.plan(WALK), WALK_TOP),
            ])
            .collect()
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

/// A block of the building: its plan as `[u0, v0, u1, v1]`, and the height of its flat roof at the front and at the back.
struct Block {
    plan: [f32; 4],
    front: f32,
    back: f32,
}

const MAIN: Block = Block {
    plan: [0.0, 0.0, 10.8, 19.9],
    front: 26.1,
    back: 24.95,
};
const MIDDLE: Block = Block {
    plan: [10.8, 4.2, 14.9, 19.9],
    front: 25.85,
    back: 24.95,
};
const CHAPEL: Block = Block {
    plan: [14.9, 2.4, 25.7, 20.8],
    front: 22.5,
    back: 22.5,
};
const BLOCKS: [Block; 3] = [MAIN, MIDDLE, CHAPEL];
/// How deep the band of metal round each roof is.
const BAND: f32 = 0.6;

const CANOPY: [f32; 4] = [10.8, -0.5, 14.9, 4.2];
const CANOPY_TOP: f32 = 21.8;
/// The terrace before the chapel, the height of its floor and of the entrance's, and the top of the wall round it.
const TERRACE: [f32; 4] = [14.9, -0.5, 25.7, 2.4];
const ENTRY: f32 = 18.5;
const PARAPET: f32 = 19.42;
/// At the back: a porch, and a covered walk over the car park.
const PORCH: [f32; 4] = [11.3, 19.9, 14.9, 21.9];
const PORCH_TOP: f32 = 21.7;
const WALK: [f32; 4] = [6.3, 19.9, 7.5, 29.3];
const WALK_TOP: f32 = 21.9;
const FOOT: f32 = 14.6;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-322.2, 391.7, 90.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);
    grounds::build(&mut m);
    m
});
