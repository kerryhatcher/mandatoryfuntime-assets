//! 1511 Hardeman Ave: a long lot of woods and brush with a creek through it.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0153"],
    address: "1511 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1384.6, 524.6), true);

pub static HOME: Home = Home {
    at: [-1323.10, 572.06, -109.0],
    floor: 10.61,
    yard: Yard {
        trees: &[
            [-1410.5, 454.0, 7.0, 25.4],
            [-1405.0, 449.5, 7.0, 23.1],
            [-1417.5, 450.0, 5.0, 22.4],
            [-1396.5, 520.0, 7.0, 20.9],
            [-1391.0, 444.5, 7.0, 18.7],
            [-1372.5, 454.0, 7.0, 17.9],
            [-1378.0, 524.0, 3.5, 17.8],
            [-1371.0, 496.5, 7.0, 16.5],
            [-1405.0, 498.5, 7.0, 16.1],
            [-1372.0, 465.5, 7.0, 15.7],
            [-1378.5, 455.5, 4.0, 14.3],
            [-1360.0, 539.5, 7.0, 13.8],
            [-1382.0, 554.5, 3.0, 13.4],
            [-1404.5, 474.5, 3.5, 11.9],
            [-1371.0, 533.5, 7.0, 11.4],
            [-1417.0, 468.0, 7.0, 11.4],
            [-1401.0, 490.0, 7.0, 10.7],
            [-1377.0, 512.5, 3.5, 10.8],
            [-1362.5, 546.0, 5.5, 10.6],
            [-1406.5, 485.5, 7.0, 9.9],
            [-1408.0, 469.0, 5.0, 10.4],
            [-1393.5, 546.5, 7.0, 9.8],
            [-1366.5, 540.0, 7.0, 9.0],
            [-1399.0, 497.0, 7.0, 8.5],
        ],
        lot: &[
            [-1371.2, 432.4],
            [-1424.2, 448.2],
            [-1418.9, 467.2],
            [-1393.0, 534.0],
            [-1399.4, 537.1],
            [-1376.5, 590.5],
            [-1368.7, 585.9],
            [-1374.0, 573.9],
            [-1350.3, 555.2],
            [-1370.0, 521.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
