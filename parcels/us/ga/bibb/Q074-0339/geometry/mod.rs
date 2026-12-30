//! 430 Spring St: a paved car park with a ramp and two marked spaces for the disabled.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0339"],
    address: "430 Spring St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-481.8, 211.5), true);

pub static HOME: Home = Home {
    at: [-463.32, 217.64, -90.3],
    floor: 10.75,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[12.0, 36.2], [11.8, 0.5], [0.0, 0.6], [0.2, 36.3]])],
        lot: &[[-463.5, 205.2], [-500.2, 205.4], [-500.2, 217.8], [-463.3, 217.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
