//! 1078 College Street: the drive and car park of the arts centre in the old church next door.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0493"],
    address: "1078 College St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-957.0, 1212.0), true);

pub static HOME: Home = Home {
    at: [-931.56, 1220.80, -91.5],
    floor: 29.72,
    yard: Yard {
        trees: &[
            [-943.0, 1204.5, 7.0, 15.0],
            [-977.5, 1205.5, 4.5, 8.1],
            [-960.5, 1220.0, 2.0, 3.1],
        ],
        lot: &[[-932.1, 1201.6], [-982.2, 1203.6], [-981.8, 1222.0], [-931.9, 1220.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
