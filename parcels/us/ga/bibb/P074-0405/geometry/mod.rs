//! 1725 Rembert Ave: a narrow empty lot under trees, the last before the interstate.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0405"],
    address: "1725 Rembert Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1497.4, 1296.7), true);

pub static HOME: Home = Home {
    at: [-1494.20, 1314.52, -90.2],
    floor: 22.28,
    yard: Yard {
        trees: &[[-1496.0, 1307.5, 7.0, 21.6], [-1498.0, 1289.0, 7.0, 16.7]],
        lot: &[
            [-1494.3, 1278.9],
            [-1500.6, 1279.0],
            [-1500.2, 1314.5],
            [-1494.5, 1314.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
