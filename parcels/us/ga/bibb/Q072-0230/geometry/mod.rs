//! 1036 Walnut Street: open ground with grass and a shared drive, before a group of town houses that stand back from the street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0230"],
    address: "1036 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-792.9, -184.4), true);

pub static HOME: Home = Home {
    at: [-787.69, -157.61, -89.5],
    floor: 17.75,
    yard: Yard {
        trees: &[[-793.5, -163.0, 2.0, 19.0]],
        lot: &[
            [-787.4, -204.7],
            [-796.4, -204.8],
            [-796.2, -196.8],
            [-796.6, -157.9],
            [-787.7, -157.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
