//! 1535 Hardeman Ave: an empty lot with grass before and woods behind.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0152"],
    address: "1535 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1394.7, 567.3), true);

pub static HOME: Home = Home {
    at: [-1374.82, 591.44, -114.4],
    floor: 11.12,
    yard: Yard {
        trees: &[
            [-1406.0, 548.0, 7.0, 11.6],
            [-1403.0, 555.5, 7.0, 9.5],
            [-1400.0, 543.5, 7.0, 8.3],
            [-1397.0, 562.5, 7.0, 7.6],
        ],
        lot: &[[-1399.4, 537.1], [-1413.3, 543.7], [-1389.5, 598.1], [-1376.5, 590.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
