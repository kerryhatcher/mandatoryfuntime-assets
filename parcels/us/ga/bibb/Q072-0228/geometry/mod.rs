//! 1040 Walnut Street: open ground with grass and a shared drive, before a group of town houses that stand back from the street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0228"],
    address: "1040 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-811.0, -177.8), true);

pub static HOME: Home = Home {
    at: [-805.96, -158.20, -88.4],
    floor: 18.87,
    yard: Yard {
        trees: &[
            [-810.0, -197.0, 5.5, 23.3],
            [-816.5, -162.5, 7.0, 18.2],
            [-812.5, -170.0, 5.0, 17.8],
            [-812.0, -186.0, 5.5, 15.9],
        ],
        lot: &[[-805.6, -197.0], [-815.3, -197.2], [-817.2, -158.5], [-806.0, -158.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
