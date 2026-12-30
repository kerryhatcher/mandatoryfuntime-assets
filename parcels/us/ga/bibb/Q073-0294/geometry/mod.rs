//! 1384 Hardeman Ave: the west part of the yard for vans, at the corner of Monroe Street.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0294"],
    address: "1384 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1199.4, 578.6), true);

pub static HOME: Home = Home {
    at: [-1174.79, 599.93, -105.0],
    floor: 20.25,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[48.7, 27.6], [48.3, 0.8], [10.9, 2.5], [10.8, 25.3]])],
        trees: &[
            [-1215.0, 572.5, 4.0, 15.3],
            [-1188.0, 596.5, 2.0, 11.2],
            [-1198.0, 596.0, 3.0, 3.4],
            [-1193.5, 595.0, 3.5, 3.4],
        ],
        lot: &[[-1188.7, 547.9], [-1223.9, 557.5], [-1209.9, 609.3], [-1175.2, 599.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
