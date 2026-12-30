//! 406 College Street: an empty corner lot with grass and trees.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0569"],
    address: "406 College St",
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

crate::home_detail!(Vec2::new(-930.5, 264.4), true);

pub static HOME: Home = Home {
    at: [-915.43, 269.71, -113.5],
    floor: 29.06,
    yard: Yard {
        trees: &[[-928.5, 265.5, 2.0, 2.9]],
        lot: &[[-915.7, 269.8], [-924.7, 248.4], [-943.1, 261.5], [-938.4, 277.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
