//! 851 Forsyth St: the open parking lot behind High Street, shaded at the north end.
//!
//! Sources are in `notes/forsyth-open-lots.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0630"],
    address: "851 Forsyth St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Broad entrance and tree belt, no clear painted divisions",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Edges under trees, inferred stripe positions beneath vehicles and small changes in level",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-431.1, 571.4), true);

pub static HOME: Home = Home {
    at: [-416.05, 586.58, -91.2],
    floor: 17.04,
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [0.0, 4.9],
                [3.1, 0.0],
                [35.0, 0.0],
                [29.0, 9.0],
                [27.0, 24.0],
                [31.0, 34.1],
                [0.4, 34.6],
            ],
        )],
        trees: &[
            [-435.0, 553.5, 5.0, 11.5],
            [-446.5, 557.5, 5.0, 9.7],
            [-429.5, 555.5, 5.0, 8.8],
        ],
        lot: &[
            [-416.9, 549.8],
            [-450.9, 550.4],
            [-450.7, 586.9],
            [-420.9, 586.7],
            [-416.1, 583.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
