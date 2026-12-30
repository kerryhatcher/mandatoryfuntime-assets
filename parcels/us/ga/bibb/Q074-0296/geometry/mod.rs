//! 956 Magnolia St: an empty wedge of woods that narrows to a point.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0296"],
    address: "956 Magnolia St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-583.2, 269.8), true);

pub static HOME: Home = Home {
    at: [-559.15, 304.82, -116.1],
    floor: 12.36,
    yard: Yard {
        trees: &[
            [-578.0, 287.0, 7.0, 17.8],
            [-577.5, 280.5, 5.0, 17.3],
            [-592.5, 249.0, 5.0, 13.7],
            [-587.0, 264.5, 3.0, 14.1],
            [-590.0, 244.5, 2.5, 11.1],
            [-595.5, 255.5, 7.0, 10.0],
        ],
        lot: &[
            [-565.8, 307.8],
            [-589.8, 242.4],
            [-590.2, 241.2],
            [-603.2, 248.8],
            [-567.2, 308.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
