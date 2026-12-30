//! 1030 Walnut Street: open ground with grass and a shared drive, before a group of town houses that stand back from the street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0663"],
    address: "1030 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-769.3, -176.8), true);

pub static HOME: Home = Home {
    at: [-760.23, -156.73, -90.4],
    floor: 16.54,
    yard: Yard {
        trees: &[[-773.5, -158.5, 6.5, 17.9], [-765.0, -163.5, 7.0, 13.3]],
        lot: &[[-760.5, -196.8], [-778.6, -196.5], [-777.5, -157.3], [-760.6, -156.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
