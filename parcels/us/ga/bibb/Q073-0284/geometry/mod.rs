//! 581 Arlington Place: an empty lot under trees. No house stands on it.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0284"],
    address: "581 Arlington Pl",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "That no building stands here",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1083.2, 635.6), true);

pub static HOME: Home = Home {
    at: [-1046.53, 634.90, -104.9],
    floor: 26.78,
    yard: Yard {
        trees: &[
            [-1052.5, 631.5, 7.0, 19.9],
            [-1105.5, 633.0, 5.5, 11.8],
            [-1118.0, 642.5, 3.5, 10.6],
            [-1112.0, 636.5, 7.0, 10.7],
            [-1092.0, 638.0, 6.5, 9.3],
            [-1084.0, 636.5, 6.5, 7.9],
            [-1071.0, 633.0, 6.0, 7.3],
            [-1065.5, 630.5, 3.5, 5.9],
            [-1061.0, 624.0, 2.5, 4.0],
        ],
        lot: &[[-1051.1, 618.0], [-1119.9, 636.3], [-1115.3, 653.1], [-1046.5, 634.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
