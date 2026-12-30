//! 477 Cotton Ave: a lawn with trees, where a house stood that was drawn and photographed for the Historic American Buildings Survey and is gone.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0374"],
    address: "477 Cotton Ave",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The house is gone: only grass and trees are on the lot",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-195.7, 273.6), true);

pub static HOME: Home = Home {
    at: [-173.94, 280.03, -88.3],
    floor: 6.11,
    yard: Yard {
        trees: &[
            [-198.5, 271.5, 5.5, 13.9],
            [-202.0, 270.0, 5.5, 13.6],
            [-213.5, 272.0, 2.0, 11.8],
            [-209.0, 278.5, 2.0, 5.3],
        ],
        lot: &[[-173.6, 268.2], [-214.2, 268.2], [-214.2, 278.9], [-180.9, 278.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
