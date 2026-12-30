//! 940 Walnut Street: the lot of a house of 1900 that burned down in May 2024.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0062"],
    address: "940 Walnut St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "That the house burned on 5 May 2024; its remains still lay there in the last picture that was found",
            known: Known::Seen,
            from: "News photos of May 2024 and the map page of a county planning packet of January 2026",
        },
        Evidence {
            what: "The low brick walls of its base, which stand for the remains",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-588.0, -185.0));

pub static HOME: Home = Home {
    at: [-583.67, -156.37, -89.9],
    floor: 5.81,
    yard: Yard {
        walls: &[(
            &[
                [35.53, 9.39],
                [37.45, -2.46],
                [22.64, -4.86],
                [20.72, 6.99],
                [35.53, 9.39],
            ],
            0.35,
            0.45,
            Mat::RedBrick,
        )],
        trees: &[
            [-597.5, -162.0, 5.5, 19.9],
            [-593.5, -171.0, 4.0, 10.5],
            [-586.0, -169.0, 2.5, 3.3],
        ],
        lot: &[[-584.4, -194.6], [-598.3, -195.2], [-598.6, -156.5], [-583.7, -156.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
