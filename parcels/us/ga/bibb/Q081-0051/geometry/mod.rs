//! 862-864 Spring St: a mown lot with a row of evergreens, where the A.E. Barnes Duplexes stood. They are gone.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0051"],
    address: "862-864 Spring St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The duplexes are gone: only grass is on the lot",
            known: Known::Seen,
            from: "The county aerial photo of 2025, and the lidar of 2019-20, which has no building there",
        },
        Evidence {
            what: "The row of evergreens",
            known: Known::Measured,
            from: "The county aerial photo of 2025 for the places, the lidar of 2019-20 for the heights",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-468.8, 919.4), true);

pub static HOME: Home = Home {
    at: [-450.45, 930.82, -88.8],
    floor: 25.25,
    yard: Yard {
        beds: &[&[[28.3, 1.3], [28.4, -3.7], [4.4, -4.2], [4.3, 0.8]]],
        paved: &[(
            Mat::Asphalt,
            &[
                [2.4, 38.6],
                [2.2, 14.6],
                [0.4, 0.2],
                [0.0, -10.0],
                [1.8, -9.9],
                [2.4, 0.1],
                [3.0, 38.6],
            ],
        )],
        shrubs: &[
            ([26.8, 0.1], 1.3, 2.6, Mat::DarkLeaf),
            ([24.7, -2.1], 1.2, 1.6, Mat::DarkLeaf),
            ([23.8, 0.0], 1.2, 1.5, Mat::DarkLeaf),
            ([21.7, -2.2], 1.2, 1.4, Mat::DarkLeaf),
            ([19.5, -0.0], 1.2, 1.5, Mat::DarkLeaf),
            ([17.4, -2.1], 1.2, 1.4, Mat::DarkLeaf),
            ([15.3, 0.4], 1.1, 1.4, Mat::DarkLeaf),
            ([13.9, -2.2], 1.2, 1.7, Mat::DarkLeaf),
            ([11.3, -1.2], 1.1, 1.6, Mat::DarkLeaf),
            ([8.9, -2.8], 1.3, 1.5, Mat::DarkLeaf),
            ([6.5, -0.5], 1.1, 2.0, Mat::DarkLeaf),
        ],
        lot: &[
            [-489.4, 905.3],
            [-488.7, 927.4],
            [-464.9, 928.2],
            [-450.4, 930.8],
            [-450.6, 905.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
