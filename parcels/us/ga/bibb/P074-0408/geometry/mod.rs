//! 1675 Rembert Ave: an empty lot under trees.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0408"],
    address: "1675 Rembert Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1449.0, 1296.3), true);

pub static HOME: Home = Home {
    at: [-1439.96, 1314.45, -90.5],
    floor: 24.03,
    yard: Yard {
        trees: &[
            [-1442.0, 1284.0, 7.0, 19.1],
            [-1440.5, 1294.5, 5.0, 18.1],
            [-1441.0, 1308.5, 2.5, 15.6],
            [-1452.0, 1284.5, 7.0, 15.1],
            [-1444.5, 1303.0, 3.5, 14.4],
        ],
        lot: &[
            [-1440.3, 1277.9],
            [-1458.1, 1278.2],
            [-1457.7, 1314.4],
            [-1440.0, 1314.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
