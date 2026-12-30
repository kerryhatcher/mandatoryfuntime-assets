//! 965 College Street: an empty lot of grass with a few trees, with an alley behind.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0486"],
    address: "965 College St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1030.8, 1107.7), true);

pub static HOME: Home = Home {
    at: [-1012.13, 1114.94, -90.7],
    floor: 29.47,
    yard: Yard {
        trees: &[
            [-1040.5, 1115.0, 6.5, 15.3],
            [-1022.0, 1103.5, 3.0, 12.1],
            [-1017.0, 1106.0, 3.0, 11.0],
            [-1048.0, 1101.5, 3.0, 7.3],
            [-1047.0, 1107.5, 3.0, 3.1],
        ],
        lot: &[
            [-1012.6, 1100.1],
            [-1049.2, 1100.7],
            [-1049.2, 1115.1],
            [-1012.1, 1114.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
