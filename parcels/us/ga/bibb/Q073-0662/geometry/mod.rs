//! 633 Arlington Place: an empty, overgrown lot. A house that was approved in 2018 had not been built by 2025.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0662"],
    address: "633 Arlington Pl",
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

crate::home_detail!(Vec2::new(-1051.1, 728.1), true);

pub static HOME: Home = Home {
    at: [-1023.09, 725.70, -105.5],
    floor: 27.88,
    yard: Yard {
        trees: &[
            [-1033.0, 721.5, 7.0, 17.2],
            [-1055.5, 728.0, 7.0, 16.4],
            [-1049.0, 723.5, 5.0, 16.2],
            [-1071.5, 734.0, 7.0, 11.3],
        ],
        lot: &[[-1023.3, 725.7], [-1025.9, 715.7], [-1079.2, 730.5], [-1076.2, 740.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
