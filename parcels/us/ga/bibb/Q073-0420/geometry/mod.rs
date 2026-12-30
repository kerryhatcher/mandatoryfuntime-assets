//! 825 College Street: an empty lot with a lawn under tall trees.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0420"],
    address: "825 College St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Lawn and trees, no building",
            known: Known::Seen,
            from: "Aerial photo of the county, 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-955.3, 1017.8), true);

pub static HOME: Home = Home {
    at: [-936.66, 1035.46, -63.0],
    floor: 26.60,
    yard: Yard {
        trees: &[
            [-947.5, 1025.5, 7.0, 18.7],
            [-946.5, 1016.5, 4.0, 16.1],
            [-970.5, 1015.5, 7.0, 11.3],
        ],
        lot: &[
            [-960.1, 1018.4],
            [-974.4, 1010.6],
            [-976.6, 1015.1],
            [-936.7, 1035.5],
            [-929.4, 1020.2],
            [-954.6, 1007.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
