//! Becky Cummings Park on Atkins Drive: an old track for small cycles and a court, and a play ground under the trees.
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
    address: "Becky Cummings Park, 3326 Atkins Drive",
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
    name: "Becky Cummings Park",
    areas: &[
        Area(
            Mat::Asphalt,
            3,
            &[
                [-4354.8, 2375.8],
                [-4350.8, 2366.2],
                [-4330.4, 2373.6],
                [-4335.4, 2384.6],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-4420.0, 2344.2],
                [-4417.0, 2340.4],
                [-4412.0, 2343.0],
                [-4403.6, 2351.6],
                [-4406.8, 2357.0],
                [-4411.6, 2352.4],
            ],
        ),
    ],
    walks: &[Walk(
        Mat::Asphalt,
        2.6,
        &[
            [-4379.0, 2358.6],
            [-4378.4, 2361.2],
            [-4368.0, 2365.0],
            [-4359.6, 2367.6],
            [-4355.4, 2366.6],
            [-4354.0, 2363.6],
            [-4355.2, 2360.4],
            [-4358.6, 2358.4],
            [-4366.0, 2357.8],
            [-4374.0, 2356.4],
            [-4378.0, 2357.0],
            [-4379.0, 2358.6],
        ],
    )],
    lows: &[Low(
        0.2,
        0.2,
        Mat::Bark,
        &[
            [-4420.0, 2344.2],
            [-4411.6, 2352.4],
            [-4406.8, 2357.0],
            [-4403.6, 2351.6],
        ],
    )],
    set: &[
        Fix(Set::Swings(1, C(0x6a5f52)), [-4412.6, 2347.6, 45.0]),
        Fix(Set::Table, [-4321.8, 2384.8, 0.0]),
    ],
    walk: ([-4365.0, 2374.0], [-4372.0, 2368.0], 52.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-4366.0, 2361.6), true);
