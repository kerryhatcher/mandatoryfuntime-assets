//! 1500 Hardeman Ave: cleared land with grass and trees, crossed by a drive to the buildings behind.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0657"],
    address: "1500 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1325.8, 626.7), true);

pub static HOME: Home = Home {
    at: [-1298.46, 651.98, -106.1],
    floor: 14.27,
    yard: Yard {
        trees: &[
            [-1308.5, 619.5, 7.0, 19.7],
            [-1311.0, 611.0, 4.0, 16.5],
            [-1316.0, 597.5, 3.5, 8.9],
        ],
        lot: &[
            [-1339.4, 601.1],
            [-1343.2, 601.8],
            [-1328.5, 654.9],
            [-1327.6, 659.5],
            [-1299.7, 652.3],
            [-1316.3, 590.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
