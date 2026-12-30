//! 637 Arlington Place: an empty, wooded lot.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0353"],
    address: "637 Arlington Pl",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "That no building stands here",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1048.4, 738.1), true);

pub static HOME: Home = Home {
    at: [-1020.50, 735.73, -105.5],
    floor: 27.95,
    yard: Yard {
        trees: &[[-1049.5, 742.0, 2.0, 12.4]],
        lot: &[[-1023.3, 725.7], [-1076.2, 740.4], [-1073.3, 750.4], [-1020.7, 735.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
