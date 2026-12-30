//! 926 Walnut Street: an empty lot, on which a house of 1890 stood until it burned down in May 2024.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0060"],
    address: "926 Walnut St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "That the house burned down on 5 May 2024 and the lot was cleared",
            known: Known::Seen,
            from: "News photos of May 2024 and the map page of a county planning packet of January 2026",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-561.0, -186.0));

pub static HOME: Home = Home {
    at: [-557.52, -172.75, -90.0],
    floor: 4.14,
    yard: Yard {
        trees: &[[-561.5, -174.5, 5.0, 20.3]],
        lot: &[[-557.8, -194.3], [-568.3, -194.5], [-568.4, -172.8], [-557.5, -172.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
