//! 446 Spring St: the edge of a car park, with a belt of shrubs and small trees.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0340"],
    address: "446 Spring St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-481.7, 223.2), true);

pub static HOME: Home = Home {
    at: [-463.17, 228.70, -90.2],
    floor: 11.35,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[10.8, 32.8], [10.7, 0.6], [7.1, 0.6], [7.2, 32.8]])],
        shrubs: &[
            ([3.22, 34.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.21, 30.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.2, 26.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.18, 22.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.17, 18.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.15, 14.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.14, 10.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.12, 6.82], 1.1, 1.8, Mat::DarkLeaf),
            ([3.11, 2.82], 1.1, 1.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-482.5, 225.5, 3.0, 6.5],
            [-474.0, 223.5, 3.5, 5.7],
            [-495.0, 226.5, 4.5, 5.2],
            [-488.0, 226.5, 4.5, 7.1],
            [-471.0, 228.5, 3.0, 5.0],
            [-477.5, 227.0, 6.5, 5.3],
            [-467.5, 225.0, 6.0, 3.9],
        ],
        lot: &[[-500.2, 217.8], [-500.1, 228.6], [-463.2, 228.7], [-463.3, 217.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
