//! Riverview Park: a play ground at the edge of the woods by Riverview Road.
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
    address: "Riverview Park, 2753 Riverview Road",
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
    name: "Riverview Park",
    areas: &[
        Area(
            Mat::Mulch,
            3,
            &[
                [-5160.0, -1947.8],
                [-5151.0, -1940.8],
                [-5156.6, -1933.8],
                [-5165.6, -1940.8],
            ],
        ),
        Area(
            Mat::Dirt,
            2,
            &[
                [-5150.0, -1932.0],
                [-5143.0, -1936.6],
                [-5138.0, -1934.0],
                [-5135.6, -1930.6],
                [-5128.0, -1930.6],
                [-5128.0, -1923.0],
                [-5138.0, -1920.6],
                [-5148.0, -1917.0],
                [-5151.0, -1920.0],
            ],
        ),
    ],
    lows: &[Low(
        0.2,
        0.2,
        Mat::Bark,
        &[
            [-5165.6, -1940.8],
            [-5160.0, -1947.8],
            [-5151.0, -1940.8],
            [-5156.6, -1933.8],
        ],
    )],
    set: &[Fix(
        Set::Tower(C(0x7a6a50), C(0xcfc095), C(0xc8b27a)),
        [-5158.4, -1940.4, -15.0],
    )],
    walk: ([-5147.0, -1932.0], [-5152.0, -1936.0], 24.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-5158.4, -1940.4), true);
