//! 1503 Hardeman Ave: a strip of grass, rubble and trees beside a drain with banks of concrete.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0130"],
    address: "1503 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1359.3, 570.2), true);

pub static HOME: Home = Home {
    at: [-1341.97, 566.86, -125.4],
    floor: 11.29,
    yard: Yard {
        trees: &[
            [-1349.5, 566.5, 3.0, 6.9],
            [-1355.0, 567.5, 2.0, 5.4],
            [-1359.5, 563.5, 2.5, 2.7],
        ],
        lot: &[[-1344.2, 565.8], [-1350.3, 555.2], [-1374.0, 573.9], [-1368.7, 585.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
