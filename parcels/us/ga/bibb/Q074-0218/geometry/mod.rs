//! 837 Cherry St: a small lot of trees and undergrowth with a bench and an urn by the pavement.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0218"],
    address: "837 Cherry St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The stone bench and the urn are known from one picture but not where they stand, so they are left out",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-391.4, 116.2), true);

pub static HOME: Home = Home {
    at: [-384.48, 132.35, -90.8],
    floor: 5.40,
    yard: Yard {
        trees: &[
            [-397.0, 105.0, 7.0, 15.7],
            [-397.5, 113.5, 2.5, 14.0],
            [-385.0, 104.0, 7.0, 12.8],
            [-388.5, 112.0, 3.0, 12.4],
            [-388.0, 100.5, 4.5, 11.1],
            [-391.0, 117.5, 2.5, 12.8],
            [-395.0, 117.5, 2.5, 8.8],
            [-396.5, 125.5, 2.0, 10.6],
            [-387.0, 130.5, 1.5, 4.9],
        ],
        lot: &[[-385.0, 100.1], [-398.5, 100.0], [-397.7, 132.5], [-384.5, 132.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
