//! 415 Spring St: an open lawn at Cherry Street with a white fence along the park beside it.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0278"],
    address: "415 Spring St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Lawn, tree and white fence",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-582.1, 172.2), true);

pub static HOME: Home = Home {
    at: [-559.79, 176.84, -117.3],
    floor: 11.20,
    yard: Yard {
        trees: &[
            [-580.5, 162.0, 7.0, 18.3],
            [-564.5, 172.0, 7.0, 13.6],
            [-595.0, 166.5, 2.5, 6.1],
        ],
        lot: &[
            [-593.2, 155.5],
            [-602.9, 161.4],
            [-586.5, 187.0],
            [-580.5, 183.2],
            [-579.1, 186.1],
            [-559.8, 176.8],
            [-572.6, 155.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
