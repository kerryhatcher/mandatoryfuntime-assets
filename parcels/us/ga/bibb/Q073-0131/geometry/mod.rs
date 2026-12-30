//! 1465 Georgia Ave: thick trees and brush beside a creek.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0131"],
    address: "1465 Georgia Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1354.4, 536.2), true);

pub static HOME: Home = Home {
    at: [-1330.54, 558.17, -119.1],
    floor: 10.85,
    yard: Yard {
        trees: &[
            [-1364.5, 517.5, 7.0, 18.2],
            [-1353.0, 525.5, 5.0, 17.7],
            [-1351.0, 534.0, 7.0, 17.9],
            [-1365.5, 528.5, 7.0, 14.8],
            [-1345.5, 558.5, 2.5, 10.2],
        ],
        lot: &[
            [-1359.8, 508.1],
            [-1370.2, 510.4],
            [-1370.0, 521.9],
            [-1350.3, 555.2],
            [-1344.2, 565.8],
            [-1331.9, 555.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
