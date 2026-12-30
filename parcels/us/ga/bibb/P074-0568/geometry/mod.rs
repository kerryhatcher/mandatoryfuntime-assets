//! 1641 Coleman Avenue: an empty lot with a lawn.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0568"],
    address: "1641 Coleman Ave",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "That no building stands here",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1413.8, 1553.7), true);

pub static HOME: Home = Home {
    at: [-1405.11, 1571.32, -90.5],
    floor: 34.84,
    yard: Yard {
        trees: &[
            [-1417.5, 1536.5, 3.5, 4.1],
            [-1414.0, 1558.0, 4.0, 3.7],
            [-1414.0, 1555.5, 3.5, 3.7],
        ],
        lot: &[
            [-1405.7, 1536.1],
            [-1422.3, 1536.1],
            [-1422.0, 1571.4],
            [-1405.1, 1571.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
