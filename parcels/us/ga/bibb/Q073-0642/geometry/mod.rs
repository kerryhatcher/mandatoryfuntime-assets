//! 1550 Hardeman Ave: an empty car park with kerbs and a row of clipped shrubs.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0642"],
    address: "1550 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1384.7, 629.4), true);

pub static HOME: Home = Home {
    at: [-1366.98, 657.95, -94.5],
    floor: 14.71,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[41.7, 20.8], [40.3, 3.4], [4.4, 6.2], [5.8, 23.6]])],
        trees: &[[-1392.5, 630.5, 1.5, 7.7]],
        lot: &[
            [-1389.8, 615.7],
            [-1395.7, 619.2],
            [-1394.0, 658.2],
            [-1369.9, 658.2],
            [-1370.9, 607.8],
            [-1387.7, 617.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
