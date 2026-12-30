//! 818 Pine St: a grass field with a paved yard behind it. No building stands there, and no picture of one was found.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q082-0477"],
    address: "818 Pine St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No building is on the lot",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "The paved yard and the bed at its edge",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-46.2, 734.7), true);

pub static HOME: Home = Home {
    at: [-59.21, 704.27, 90.1],
    floor: 2.97,
    yard: Yard {
        beds: &[&[[31.2, 0.6], [31.2, 15.2], [37.7, 15.4], [38.2, 0.6]]],
        paved: &[(Mat::Asphalt, &[[38.2, 0.4], [37.7, 15.5], [51.7, 15.6], [51.8, 0.5]])],
        trees: &[[-48.5, 737.0, 2.0, 5.2]],
        lot: &[
            [-36.0, 704.8],
            [-59.2, 704.3],
            [-58.8, 756.1],
            [-43.6, 756.0],
            [-43.7, 743.5],
            [-36.2, 743.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
