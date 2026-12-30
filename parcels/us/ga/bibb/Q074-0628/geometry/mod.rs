//! 878 Forsyth St: the planted corner beside the drive at 860.
//!
//! Sources are in `notes/forsyth-open-lots.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0628"],
    address: "878 Forsyth St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Paving under a spreading tree and a bed beside the drive",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Edges under trees, inferred stripe positions beneath vehicles and small changes in level",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-444.0, 636.1), true);

pub static HOME: Home = Home {
    at: [-439.90, 639.80, -93.9],
    floor: 18.40,
    yard: Yard {
        beds: &[&[[0.8, 7.6], [5.2, 7.3], [7.1, 4.3], [2.7, 2.7]]],
        paved: &[(
            Mat::Asphalt,
            &[[0.0, 0.5], [10.0, 0.0], [7.1, 4.3], [2.7, 2.7], [0.8, 7.6]],
        )],
        lot: &[[-440.4, 639.8], [-440.6, 629.8], [-447.5, 635.2], [-447.5, 639.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
