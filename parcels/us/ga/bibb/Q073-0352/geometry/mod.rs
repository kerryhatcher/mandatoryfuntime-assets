//! 645 Arlington Place: an empty lot under trees. The lidar of 2020 shows a flat mass here, of which nothing is left on the photo of 2025.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0352"],
    address: "645 Arlington Pl",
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

crate::home_detail!(Vec2::new(-1045.4, 748.9), true);

pub static HOME: Home = Home {
    at: [-1017.47, 747.37, -105.5],
    floor: 28.01,
    yard: Yard {
        trees: &[
            [-1058.0, 748.5, 6.5, 18.6],
            [-1018.5, 747.0, 7.0, 18.1],
            [-1063.5, 754.5, 7.0, 17.8],
            [-1028.0, 744.5, 7.0, 15.6],
            [-1033.5, 741.0, 2.0, 8.0],
        ],
        lot: &[[-1017.6, 747.4], [-1020.7, 735.8], [-1073.3, 750.4], [-1070.0, 761.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
