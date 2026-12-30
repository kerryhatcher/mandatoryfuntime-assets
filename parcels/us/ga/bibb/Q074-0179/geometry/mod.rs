//! 637 Cherry St: the bare corner lot between Cherry Street and Cotton Avenue, where a low building stood until after June 2023.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0179"],
    address: "637 Cherry St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The building is gone, and the ground is bare",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-42.0, 126.0));

pub static HOME: Home = Home {
    at: [-53.00, 130.00, 0.0],
    floor: 0.89,
    yard: Yard {
        paved: &[(
            Mat::Dirt,
            &[[16.0, 19.5], [13.1, 19.5], [9.2, 14.1], [0.0, 0.6], [16.7, 0.3]],
        )],
        lot: &[
            [-37.0, 110.5],
            [-39.9, 110.5],
            [-43.8, 115.9],
            [-53.0, 129.4],
            [-36.3, 129.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
