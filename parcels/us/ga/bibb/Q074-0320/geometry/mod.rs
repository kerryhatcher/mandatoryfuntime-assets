//! Washington Avenue Presbyterian Church, 939 Washington Avenue: red brick of 1904 round a wooden church of 1869, with a
//! tower at its western corner, a porch on tan piers, and one large room that visitors can walk into.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-939.md`.

mod furniture;
mod grounds;
mod inside;
mod outside;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Site, iron_rail},
            kit::Model,
            outdoors::{self, handrail, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0320"],
    address: "939 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the church, its roof, the tower with its two roofs, and the porch",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m. The county's outline of 2022 lies 1.6 m further west",
        },
        Evidence {
            what: "Front: brick with raised tan corners, pointed and round windows, cream cornices, porch with four piers, doors, plaque, name board, pots, shrubs, steps, and the ramp with its rails",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Paved yard behind and to the east, with three concrete slabs, and the lid in the pavement",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Sanctuary: level ceiling, orange walls, two pointed windows behind the pulpit and more in the sides, one aisle with red carpet, pews with ochre ends and dark red tops, brass chandelier, lamps, piano, organ behind a low rail, and a door on the right",
            known: Known::Seen,
            from: "Photo of a talk of May 2016, historicmacon.org",
        },
        Evidence {
            what: "Number of windows in the eastern side and of rows of pews, the pulpit, and all sizes inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Western side: five pointed windows, barred windows of the basement under heavy stones, course of pale brick, pipe, the windows of the tower, board and lamp stump by the drive",
            known: Known::Seen,
            from: "The owner's photos IMG_7465 and 7467 of 28 December 2026. Places worked out from its corners, to about 0.3 m; board and stump to about 2 m",
        },
        Evidence {
            what: "Two bare trees along the western side, and the red patch in the roof",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.5 m. The heights of the trees are guessed",
        },
        Evidence {
            what: "Vestibule, the room in the tower, the eastern side and the back of the church with the windows of its basement",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The basement is left out inside, as nothing shows it. That there is one is told by historicmacon.org",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-579.0, 343.0),
    open_ground: false,

    cellars: Vec::new,
    doors: inside::doors,

    tops: || {
        vec![
            (SITE.plan([U0, V0, U1, V1]), RIDGE),
            (SITE.plan(TOWER), 44.3),
            (SITE.plan(PORCH), 32.5),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);

        grounds::draw(s);
    },
    ground: grounds::lay,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-576.5, 354.0, -25.75));

const BRICK_RED: Ink = M(Mat::RedBrick);
/// The raised brick of the corners and the piers of the porch.
const TAN: Ink = C(0xb38a6c);
const CREAM: Ink = C(0xd6c79a);
const PLASTER: Ink = C(0xe2ddcf);
const SHINGLE: Ink = C(0x7d837d);
const SLATES: Ink = C(0x555962);

/// The outer faces of the church, and of its walls inside.
const U0: f32 = -4.05;
const U1: f32 = 9.05;
const V0: f32 = -0.3;
const V1: f32 = 22.6;
const THICK: f32 = 0.4;
/// The line that the front is the same on both sides of, but for the tower.
const MIDDLE: f32 = 2.55;
const TOWER: [f32; 4] = [-4.5, -2.45, 0.2, 2.25];
const PORCH: [f32; 4] = [0.2, -3.05, 6.15, V0];
/// The bricks under the piers of the porch.
const BASES: [[f32; 4]; 2] = [[-0.95, -3.07, 0.55, -2.47], [4.65, -3.07, 6.17, -2.47]];
/// Below the lowest ground, which falls 4 m to the back.
const FOOT: f32 = 21.8;
const FLOOR: f32 = 27.55;

const EAVES: f32 = 33.4;
const RIDGE: f32 = 36.75;
/// The top of the tower's brick.
const TOWER_TOP: f32 = 37.5;
/// Half the opening of the front doors, and their height.
const DOORWAY: [f32; 2] = [0.8, 2.34];

const TOWER_DOOR: f32 = 1.1;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    grounds::build(&mut m);
    m
});
