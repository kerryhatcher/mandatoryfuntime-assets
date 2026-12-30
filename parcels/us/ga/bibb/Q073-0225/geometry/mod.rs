//! 1288 Hardeman Ave: a narrow strip with a drive and tall trees beside the house on the corner of Arlington Place.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0225"],
    address: "1288 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The house on the corner may belong to this lot; no source tells, and it stays as the map has it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1039.5, 526.0), true);

pub static HOME: Home = Home {
    at: [-1028.80, 543.02, -106.0],
    floor: 28.19,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[37.2, 2.6], [37.1, -0.5], [9.4, 0.2], [9.5, 3.3]])],
        trees: &[
            [-1035.5, 540.5, 7.0, 19.1],
            [-1037.0, 534.5, 4.0, 19.6],
            [-1040.5, 523.0, 2.0, 3.7],
        ],
        lot: &[[-1039.5, 506.0], [-1050.2, 508.9], [-1039.5, 546.1], [-1028.8, 543.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
