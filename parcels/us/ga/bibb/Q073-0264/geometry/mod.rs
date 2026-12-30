//! High Street Unitarian Universalist Church, 1085 High Street: built in red brick by the First Christian Church in 1898. Two
//! square blocks stand beside its porch, a gable rises to each side, and a low tower with the lift is at the back of Orange Street.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the lab's floor,
//! 103.0 m above sea level. The church tells which rooms it has and on which floor; no plan shows how they lie, so that is made
//! up. Sources are in `docs/research/high-st-1085.md`.

mod furniture;
mod grounds;
mod inside;
mod outside;

mod vault;

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::Model,
            outdoors::{self, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0264"],
    address: "1085 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the church, its crossing roofs, the blocks at the front and the tower at the back, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "Front: brick, windows, seven blind arches, half-round window, white gables, black awning, doors, steps, boards, shrubs",
            known: Known::Seen,
            from: "Photo of 2024 on vanishinggeorgia.com, and Google Street View, June 2023",
        },
        Evidence {
            what: "Side on Orange Street: large window, small windows, white battlements, pinnacles, covers over the basement windows, cream door under a red awning",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Which rooms there are: sanctuary with a vaulted ceiling of boards, pews with room for wheelchairs, platform with a ramp, grand piano, sound desk at the back, restrooms on the main floor, hall and classrooms below, lift to all",
            known: Known::Seen,
            from: "Told by the church on its own website, read in December 2026",
        },
        Evidence {
            what: "Where the rooms, stairs and lift lie, their sizes, colours and furniture",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Eastern side and back of the church",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-740.0, 531.0),
    open_ground: false,

    cellars: || {
        vec![
            (SITE.plan([2.95, 3.6, 14.25, 29.4]), BASE),
            (SITE.plan([2.65, 0.2, 6.75, 3.6]), BASE),
            (SITE.plan([1.8, 25.3, 2.95, 29.4]), LOW),
        ]
    },
    doors: inside::doors,

    tops: || {
        vec![
            (SITE.plan(NAVE), 47.9),
            (SITE.plan(CROSS), 47.9),
            (SITE.plan(SW), 46.4),
            (SITE.plan(SE), 46.4),
            (SITE.plan(PORTAL), 42.6),
            (SITE.plan(NW), 47.0),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);

        grounds::draw(s);
    },
    ground: grounds::lay,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-744.79, 546.95, -14.6));

const BRICK: Ink = M(Mat::RedBrick);
/// Brick that stands out a little.
const RAISED: Ink = C(0x9a4a35);
const WHITE: Ink = C(0xebe9e2);
const SHINGLE: Ink = C(0x6d706a);
const IRON: Ink = C(0x1b1c1e);

/// The line that the front is the same on both sides of. The ridge is on it too.
const MIDDLE: f32 = 8.6;
/// Where the roof of the two side gables crosses it.
const CENTRE: f32 = 13.5;
const THICK: f32 = 0.4;
const NAVE: [f32; 4] = [2.75, 3.4, 14.45, 29.6];
const CROSS: [f32; 4] = [1.95, 7.65, 15.0, 19.35];
/// The blocks at the front, the porch between them, and the tower at the back of Orange Street.
const SW: [f32; 4] = [2.45, 0.0, 6.75, 3.8];
const SE: [f32; 4] = [10.45, 0.0, 14.75, 3.8];
const PORTAL: [f32; 4] = [MIDDLE - 1.85, 0.15, MIDDLE + 1.85, 3.4];
const NW: [f32; 4] = [1.6, 25.1, 6.2, 29.6];
/// The lowest brick, the floor of the basement, that of the lobby at Orange Street, the main floor, and the platform.
const FOOT: f32 = 32.3;
const BASE: f32 = 32.7;
const LOW: f32 = 35.1;
const FLOOR: f32 = 36.0;

/// The top of the walls under the gables, the ridge, and how steep the roof is.
const WALLS: f32 = 40.2;
const RIDGE: f32 = 47.4;
const PITCH: f32 = 1.327;
const TOWER: f32 = 46.2;
/// Half the opening of the front doors, and their height.
const DOORWAY: [f32; 2] = [1.0, 2.12];
/// The middle of the door on Orange Street.
const SIDE_DOOR: f32 = 27.4;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    grounds::build(&mut m);
    m
});
