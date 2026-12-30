//! 1035 College Street: an empty lawn with large trees beside a private alley.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0482"],
    address: "1035 College St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1032.3, 1172.4), true);

pub static HOME: Home = Home {
    at: [-1015.99, 1180.78, -90.4],
    floor: 33.13,
    yard: Yard {
        trees: &[
            [-1041.0, 1178.0, 7.0, 17.3],
            [-1033.0, 1172.5, 6.5, 16.4],
            [-1044.0, 1167.5, 7.0, 15.3],
        ],
        lot: &[
            [-1016.1, 1163.9],
            [-1048.7, 1164.7],
            [-1048.4, 1180.2],
            [-1016.0, 1180.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
