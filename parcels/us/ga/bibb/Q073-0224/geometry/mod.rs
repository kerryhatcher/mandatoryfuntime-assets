//! 1458 Hardeman Ave: an empty lot under trees and brush.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0224"],
    address: "1458 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1304.1, 597.5), true);

pub static HOME: Home = Home {
    at: [-1286.62, 611.47, -107.0],
    floor: 14.22,
    yard: Yard {
        trees: &[
            [-1305.5, 590.5, 4.0, 20.5],
            [-1293.0, 607.5, 6.0, 17.4],
            [-1290.5, 603.0, 4.0, 16.6],
            [-1304.5, 607.5, 2.5, 8.1],
            [-1296.0, 598.5, 2.5, 5.1],
        ],
        lot: &[
            [-1310.7, 588.2],
            [-1316.3, 590.4],
            [-1309.1, 617.1],
            [-1288.2, 612.0],
            [-1296.3, 579.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
