//! 1008 College Street: an empty lot with grass and trees by the railway.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0490"],
    address: "1008 College St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-962.7, 1156.7), true);

pub static HOME: Home = Home {
    at: [-932.33, 1167.69, -88.7],
    floor: 24.37,
    yard: Yard {
        trees: &[
            [-952.0, 1152.5, 7.0, 20.5],
            [-942.0, 1156.5, 7.0, 20.4],
            [-977.5, 1162.5, 2.0, 4.9],
            [-965.0, 1151.0, 1.5, 4.8],
        ],
        lot: &[
            [-932.3, 1151.3],
            [-982.8, 1147.4],
            [-983.2, 1152.6],
            [-982.9, 1166.5],
            [-932.3, 1165.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
