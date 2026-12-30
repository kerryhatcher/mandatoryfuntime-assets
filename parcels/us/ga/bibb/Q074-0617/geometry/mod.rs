//! 815 Cherry St: the yard of the low brick shop with a round metal roof, which is built as one with 807 Cherry Street.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0617"],
    address: "815 Cherry St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The shop",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only; it is in the model of 807 Cherry Street",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-359.9, 129.5), true);

pub static HOME: Home = Home {
    at: [-355.27, 136.13, -90.2],
    floor: 4.63,
    yard: Yard {
        lot: &[[-355.3, 122.9], [-364.6, 122.9], [-364.6, 136.2], [-355.3, 136.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
