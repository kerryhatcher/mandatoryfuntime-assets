//! 517 College Street: an old house lot that is a gravel car park now, with a concrete drive in from the street.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0238"],
    address: "517 College St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "That no building stands here, the gravel, the drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-930.8, 504.7), true);

pub static HOME: Home = Home {
    at: [-905.92, 508.47, -105.6],
    floor: 31.49,
    yard: Yard {
        trees: &[
            [-929.5, 498.0, 5.0, 11.0],
            [-928.5, 494.5, 3.0, 10.6],
            [-913.0, 508.5, 5.5, 5.6],
            [-941.5, 517.5, 2.5, 3.5],
            [-947.5, 520.0, 3.0, 3.6],
            [-930.5, 515.0, 2.5, 2.9],
        ],
        lot: &[[-911.4, 488.9], [-955.9, 500.9], [-949.9, 520.8], [-906.1, 508.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
