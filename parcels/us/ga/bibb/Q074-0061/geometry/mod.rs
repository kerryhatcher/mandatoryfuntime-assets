//! 932 Walnut Street: an empty lot, on which a house of 1890 stood until it burned down in May 2024; a neighbour cleared it for a park.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0061"],
    address: "932 Walnut St",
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

crate::home_detail!(Vec2::new(-572.5, -186.0), true);

pub static HOME: Home = Home {
    at: [-568.39, -172.75, -89.4],
    floor: 4.82,
    yard: Yard {
        lot: &[[-568.3, -194.5], [-579.5, -194.5], [-579.6, -173.2], [-568.4, -172.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
