//! Dandy Park between South Ponce de Leon Circle and its neighbour: a long shelter of steel and two play grounds.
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
    address: "Dandy Park, 990 South Ponce de Leon Circle",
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
    name: "Dandy Park",
    areas: &[
        Area(
            Mat::Mulch,
            3,
            &[
                [-22.8, 4353.0],
                [-20.6, 4350.6],
                [-16.6, 4349.8],
                [-14.2, 4351.0],
                [-13.0, 4353.8],
                [-14.2, 4356.2],
                [-16.6, 4357.0],
                [-20.6, 4355.6],
            ],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [9.4, 4356.4],
                [22.0, 4360.4],
                [27.0, 4366.0],
                [17.0, 4369.4],
                [6.4, 4365.6],
                [6.2, 4364.0],
            ],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-6.0, 4353.8],
                [0.2, 4355.8],
                [-3.4, 4368.6],
                [-7.6, 4367.6],
                [-5.8, 4361.0],
                [-7.4, 4358.2],
            ],
        ),
        Area(
            Mat::Dirt,
            2,
            &[
                [-34.0, 4356.0],
                [-28.0, 4353.6],
                [-25.0, 4355.6],
                [-29.0, 4359.6],
                [-33.0, 4359.0],
            ],
        ),
    ],
    lows: &[
        Low(
            0.2,
            0.2,
            Mat::Bark,
            &[
                [-16.6, 4349.8],
                [-14.2, 4351.0],
                [-13.0, 4353.8],
                [-14.2, 4356.2],
                [-16.6, 4357.0],
                [-20.6, 4355.6],
                [-22.8, 4353.0],
            ],
        ),
        Low(
            0.2,
            0.2,
            Mat::Bark,
            &[
                [22.0, 4360.4],
                [9.4, 4356.4],
                [6.2, 4364.0],
                [6.4, 4365.6],
                [10.0, 4367.0],
            ],
        ),
    ],
    set: &[
        Fix(Set::Swings(2, C(0x6a5f52)), [13.6, 4363.4, 20.0]),
        Fix(Set::Shelter(13.4, 4.2, 2.5, 3.1, C(0x7f909a)), [-3.6, 4362.0, 106.0]),
        Fix(Set::Table, [-5.0, 4366.0, 106.0]),
        Fix(Set::Table, [-3.4, 4361.0, 106.0]),
        Fix(Set::Table, [-2.0, 4357.0, 106.0]),
        Fix(Set::Table, [-19.0, 4343.4, 0.0]),
        Fix(Set::Case(1.6, 1.4, 0.8, C(0x8d8a82)), [-23.2, 4369.6, 25.0]),
    ],
    walk: ([-10.0, 4359.0], [-6.0, 4359.0], 30.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-3.6, 4362.0), false);
