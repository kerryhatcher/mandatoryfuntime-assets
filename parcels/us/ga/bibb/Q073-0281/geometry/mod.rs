//! 597 Arlington Place: an empty lot of grass and trees at the lane.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0281"],
    address: "597 Arlington Pl",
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

crate::home_detail!(Vec2::new(-1082.0, 652.1), true);

pub static HOME: Home = Home {
    at: [-1048.65, 651.11, -104.9],
    floor: 26.81,
    yard: Yard {
        trees: &[
            [-1068.5, 642.0, 5.0, 11.4],
            [-1081.5, 655.5, 7.0, 8.8],
            [-1086.0, 658.5, 4.5, 8.1],
            [-1075.0, 656.0, 4.0, 7.5],
        ],
        lot: &[[-1052.6, 636.5], [-1115.3, 653.1], [-1111.3, 667.8], [-1048.7, 651.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
