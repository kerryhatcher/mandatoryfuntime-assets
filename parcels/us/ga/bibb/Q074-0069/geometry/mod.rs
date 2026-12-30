//! 998 Walnut Street: an empty lot of grass beside 990, with a low edging along the pavement.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0069"],
    address: "998 Walnut St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-689.1, -178.8), true);

pub static HOME: Home = Home {
    at: [-681.70, -158.51, -89.6],
    floor: 12.07,
    yard: Yard {
        trees: &[[-693.5, -166.0, 3.0, 13.3]],
        lot: &[[-683.5, -195.7], [-696.1, -195.9], [-694.8, -165.2], [-681.7, -158.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
