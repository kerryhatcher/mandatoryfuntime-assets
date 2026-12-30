//! 1642 Hardeman Ave: a corner lawn with a bed of red mulch, and part of the car park of the building behind it.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0194"],
    address: "1642 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1451.6, 673.2), true);

pub static HOME: Home = Home {
    at: [-1439.39, 694.62, -92.9],
    floor: 17.35,
    yard: Yard {
        trees: &[
            [-1461.0, 674.0, 3.0, 6.0],
            [-1443.0, 663.5, 2.5, 5.1],
            [-1446.5, 674.5, 2.5, 5.0],
        ],
        lot: &[[-1441.7, 647.7], [-1461.5, 655.4], [-1461.5, 694.8], [-1441.7, 694.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
