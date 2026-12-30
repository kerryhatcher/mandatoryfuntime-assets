//! 1006 Walnut Street: an empty lot with grass, trees and the old steps of a house that is gone.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0070"],
    address: "1006 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-703.1, -180.1), true);

pub static HOME: Home = Home {
    at: [-694.84, -165.24, -87.8],
    floor: 12.82,
    yard: Yard {
        trees: &[
            [-703.0, -187.5, 3.0, 7.1],
            [-699.0, -168.0, 2.5, 7.1],
            [-702.0, -178.0, 5.0, 6.3],
            [-702.5, -172.0, 7.0, 5.9],
        ],
        lot: &[
            [-696.1, -195.9],
            [-708.3, -196.1],
            [-708.6, -171.7],
            [-707.4, -171.7],
            [-694.8, -165.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
