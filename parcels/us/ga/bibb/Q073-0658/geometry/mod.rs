//! 1502 Hardeman Ave: cleared land, mown, with cars left on the grass.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0658"],
    address: "1502 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1346.7, 632.8), true);

pub static HOME: Home = Home {
    at: [-1327.01, 662.78, -100.0],
    floor: 14.33,
    yard: Yard {
        trees: &[
            [-1361.0, 608.0, 1.5, 3.6],
            [-1352.5, 607.0, 2.0, 2.7],
            [-1355.5, 607.5, 2.0, 2.6],
        ],
        lot: &[
            [-1355.6, 604.2],
            [-1362.7, 607.0],
            [-1362.8, 669.1],
            [-1327.6, 659.5],
            [-1328.5, 654.9],
            [-1343.2, 601.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
