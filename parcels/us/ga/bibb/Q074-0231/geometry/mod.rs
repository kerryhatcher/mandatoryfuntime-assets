//! 961 Cherry St: a paved car park between the house at the corner of Nisbet Place and the one to its east.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0231"],
    address: "961 Cherry St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Asphalt and its white lines",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-612.7, 120.4), true);

pub static HOME: Home = Home {
    at: [-601.69, 135.84, -99.4],
    floor: 14.34,
    yard: Yard {
        trees: &[[-622.0, 109.0, 4.0, 6.6]],
        lot: &[
            [-607.2, 102.6],
            [-627.0, 109.3],
            [-621.9, 136.2],
            [-602.7, 136.0],
            [-604.9, 118.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
