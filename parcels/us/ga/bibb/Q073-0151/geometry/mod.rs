//! 1565 Hardeman Ave: a lot of grass with brush behind, at the corner of a lane.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0151"],
    address: "1565 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1411.4, 585.3), true);

pub static HOME: Home = Home {
    at: [-1387.26, 599.94, -115.3],
    floor: 12.96,
    yard: Yard {
        trees: &[
            [-1406.5, 563.0, 7.0, 11.3],
            [-1414.5, 566.5, 7.0, 8.9],
            [-1421.0, 574.0, 7.0, 8.6],
            [-1425.5, 578.0, 5.0, 8.6],
        ],
        lot: &[[-1406.8, 558.7], [-1434.1, 571.2], [-1415.3, 613.2], [-1389.5, 598.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
