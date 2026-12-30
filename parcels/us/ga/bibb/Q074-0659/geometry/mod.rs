//! 1028 Walnut Street: open ground with grass and a shared drive, before a group of town houses that stand back from the street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0659"],
    address: "1028 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-756.5, -176.7), true);

pub static HOME: Home = Home {
    at: [-752.09, -156.46, -90.3],
    floor: 15.97,
    yard: Yard {
        trees: &[[-759.5, -161.0, 4.5, 13.3]],
        lot: &[[-753.0, -196.8], [-760.5, -196.8], [-760.6, -156.7], [-752.1, -156.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
