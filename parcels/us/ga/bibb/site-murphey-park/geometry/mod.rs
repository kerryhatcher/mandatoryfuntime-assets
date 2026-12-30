//! Murphey Park: lawn and old trees between Ingleside Avenue and Vista Circle, with a playground.
//!
//! Places are on the map, read from the county's aerial photo of early 2025. See `world::park`. The notes are in `notes/county-parks.md` in the
//! research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Murphey Park, 2245 Ingleside Avenue",
    evidence: &[
        Evidence {
            what: "Courts, walks, play grounds, fences and what stands in them: places and sizes",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "The ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Colours, and what kind of thing each is",
            known: Known::Seen,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Heights, and the make of the play sets, tables, benches and fences",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

pub static PARK: Park = Park {
    name: "Murphey Park",
    areas: &[Area(
        Mat::Mulch,
        3,
        &[
            [-2974.6, -106.0],
            [-2972.4, -109.0],
            [-2969.4, -108.2],
            [-2967.6, -110.2],
            [-2964.4, -108.4],
            [-2963.6, -105.0],
            [-2966.2, -101.2],
            [-2969.6, -100.8],
            [-2973.6, -103.0],
        ],
    )],
    lows: &[Low(
        0.2,
        0.2,
        Mat::Bark,
        &[
            [-2966.2, -101.2],
            [-2963.6, -105.0],
            [-2964.4, -108.4],
            [-2967.6, -110.2],
            [-2969.4, -108.2],
            [-2972.4, -109.0],
            [-2974.6, -106.0],
            [-2973.6, -103.0],
        ],
    )],
    set: &[
        Fix(Set::Swings(1, C(0x8a7a50)), [-2969.0, -104.6, -10.0]),
        Fix(Set::Bench, [-2889.0, -128.8, 330.0]),
        Fix(Set::Sign(1.8, 0.9, "MURPHEY PARK"), [-2886.6, -123.0, 325.0]),
    ],
    walk: ([-2960.0, -98.0], [-2935.0, -110.0], 60.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-2969.0, -104.6), true);
