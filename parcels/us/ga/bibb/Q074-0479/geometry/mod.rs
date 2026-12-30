//! 509 D.T. Walton Way: the worn southern half of the car park behind the shop on Poplar Street, with a green bank at its back. The
//! northern half with its yellow lines is in `poplar_st_756`.
//!
//! Sources are in `notes/dt-walton-way-509-581.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0479"],
    address: "509 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "Edge of the asphalt, the worn place in it and the bed at the back, to about 0.4 m",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The low old brick wall at the foot of the bank",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
        Evidence {
            what: "Where exactly that wall runs",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-265.0, 379.0), true);

pub static HOME: Home = Home {
    at: [-280.0, 390.0, 0.0],
    floor: 13.0,
    yard: Yard {
        beds: &[&[[-1.0, 4.6], [-1.0, 14.4], [4.5, 14.4], [4.5, 4.6]]],
        paved: &[(
            Mat::Asphalt,
            &[
                [0.2, 17.7],
                [32.1, 17.7],
                [22.8, 4.6],
                [4.7, 4.6],
                [4.7, 14.6],
                [0.2, 14.6],
            ],
        )],
        paths: &[(Mat::Dirt, &[[5.6, 8.9], [8.6, 7.4]], 2.2)],
        shrubs: &[
            ([0.4, 12.9], 0.46, 1.1, Mat::DarkLeaf),
            ([2.4, 11.6], 0.46, 0.8, Mat::Ivy),
            ([0.6, 9.8], 0.46, 0.9, Mat::Ivy),
            ([2.8, 8.4], 0.46, 0.7, Mat::DarkLeaf),
            ([1.0, 6.4], 0.46, 1.0, Mat::Ivy),
        ],
        walls: &[(&[[-0.6, 17.6], [-0.6, 14.7]], 0.35, 0.9, Mat::RedBrick)],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
