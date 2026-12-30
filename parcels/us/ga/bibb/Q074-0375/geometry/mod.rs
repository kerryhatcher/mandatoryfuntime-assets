//! 463 Cotton Ave: an open lawn with two trees and two floodlights that light the wall of the building beside it. The house of 1960 is gone.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0375"],
    address: "463 Cotton Ave",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Lawn, floodlights and hedge",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "How the floodlights look from the side",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-188.0, 259.0), true);

pub static HOME: Home = Home {
    at: [-214.40, 268.20, 0.0],
    floor: 7.3,
    lumps: &[
        ([3.6, 10.8, 5.2, 11.6], -0.4, 0.6, C(0xb9b6ad)),
        ([3.7, 10.9, 4.3, 11.5], 0.6, 1.1, C(0xd9dad8)),
        ([4.5, 10.9, 5.1, 11.5], 0.6, 1.1, C(0xd9dad8)),
        ([23.9, 10.9, 25.5, 11.7], -0.6, 0.0, C(0xb9b6ad)),
        ([24.0, 11.0, 24.6, 11.6], 0.0, 0.5, C(0xd9dad8)),
        ([24.8, 11.0, 25.4, 11.6], 0.0, 0.5, C(0xd9dad8)),
    ],
    yard: Yard {
        lawns: &[&[[0.2, 17.0], [48.0, 17.0], [48.0, 11.6], [40.4, 0.2], [0.2, 0.2]]],
        hedges: &[(&[[0.6, 17.1], [13.0, 17.1]], 1.0, 2.0)],
        trees: &[[-174.0, 254.5, 3.5, 7.0], [-167.4, 255.6, 3.8, 9.1]],
        lot: &[
            [-165.3, 251.1],
            [-214.4, 250.9],
            [-214.3, 268.2],
            [-173.6, 268.2],
            [-165.3, 256.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
