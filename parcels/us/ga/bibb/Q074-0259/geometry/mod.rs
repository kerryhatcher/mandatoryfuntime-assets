//! 1079 Magnolia St: a narrow garden with a brick patio under the trees.
//!
//! Sources are in `notes/magnolia-open-grounds.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0259"],
    address: "1079 Magnolia St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tree, path, front wall and garden opening",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Board fence, brick patio and vine arch",
            known: Known::Seen,
            from: "County assessor photographs of 2012 and 2015",
        },
        Evidence {
            what: "Patio, 19 by 26 feet",
            known: Known::Measured,
            from: "County assessor record, read December 2026",
        },
        Evidence {
            what: "Position of the patio, height of the wall, path and extent of fencing",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-775.5, 310.8), true);

pub static HOME: Home = Home {
    at: [-763.44, 321.77, -121.0],
    floor: 17.91,
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[16.9, 2.6], [24.82, 2.6], [24.82, 8.39], [16.9, 8.39]])],
        walls: &[(&[[1.3, 0.2], [1.72, 9.4]], 0.23, 0.6, Mat::Concrete)],
        paths: &[(Mat::Paver, &[[2.0, 5.1], [12.0, 5.1], [16.9, 5.7]], 1.15)],
        fences: &[(&[[14.0, 9.2], [26.0, 9.2]], 1.7, Fence::Boards)],
        trees: &[[-772.5, 311.0, 7.0, 23.6]],
        lot: &[[-779.5, 295.0], [-787.6, 300.0], [-771.5, 326.5], [-763.5, 321.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
