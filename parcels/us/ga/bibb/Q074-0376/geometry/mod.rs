//! 455 First Street: the strip of lawn south of the City Auditorium, with a walled yard for its two cooling fans and a hedge round it.
//!
//! Sources are in `notes/first-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0376"],
    address: "455 First St",
    evidence: &[
        Evidence {
            what: "The walled yard, the machine with two fans, lawn, hedges, trees and floodlights",
            known: Known::Measured,
            from: "County aerial photo of 2025 and lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Lawn, crepe myrtle and hedge from the street",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "What the long grey beam by the drive is",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-190.0, 246.5), true);

pub static HOME: Home = Home {
    at: [-215.00, 251.00, 0.0],
    floor: 6.6,
    lumps: &[
        ([4.6, 2.4, 9.4, 7.0], -0.4, 2.4, C(0x9aa0a3)),
        ([4.5, 2.3, 9.5, 7.1], 2.4, 2.55, C(0x7d8488)),
        ([5.0, 2.8, 6.8, 4.6], 2.55, 2.75, C(0x4b5054)),
        ([7.2, 2.8, 9.0, 4.6], 2.55, 2.75, C(0x4b5054)),
        ([10.0, 3.0, 10.6, 6.0], -0.4, 1.2, C(0x9aa0a3)),
        ([21.0, 6.8, 30.6, 7.2], -1.3, -0.6, C(0x8b8f92)),
    ],
    yard: Yard {
        lawns: &[&[
            [12.0, 0.2],
            [48.6, 0.2],
            [48.6, 12.6],
            [38.0, 7.2],
            [27.0, 6.4],
            [15.0, 7.6],
            [12.0, 8.6],
        ]],
        hedges: &[
            (&[[2.0, -0.6], [14.4, -0.6], [14.4, 8.0]], 1.0, 1.5),
            (&[[4.0, 14.0], [9.0, 10.6], [16.0, 8.4]], 0.8, 0.7),
        ],
        walls: &[(
            &[[2.5, 8.0], [13.8, 8.0], [13.8, 0.2], [2.5, 0.2], [2.5, 8.0]],
            0.3,
            1.8,
            Mat::Stone,
        )],
        trees: &[[-166.2, 245.7, 3.0, 5.6], [-175.0, 250.0, 2.4, 5.0]],
        lot: &[
            [-214.8, 235.0],
            [-207.0, 241.0],
            [-190.0, 244.4],
            [-176.0, 242.6],
            [-165.2, 237.6],
            [-165.2, 250.8],
            [-214.8, 250.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
