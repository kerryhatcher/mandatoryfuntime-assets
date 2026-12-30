//! 1012 Walnut Street: an empty lot with grass, brush and trees.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0071"],
    address: "1012 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-714.6, -184.0), true);

pub static HOME: Home = Home {
    at: [-708.56, -171.67, -89.4],
    floor: 13.49,
    yard: Yard {
        trees: &[[-712.0, -172.0, 6.0, 10.6], [-714.5, -183.5, 2.0, 3.6]],
        lot: &[[-708.3, -196.1], [-720.7, -196.5], [-720.6, -171.8], [-708.6, -171.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
