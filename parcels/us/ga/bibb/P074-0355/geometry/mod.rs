//! 1071 Adams St: a house of 1920 under a hip roof, with a cellar storey at its back where the ground falls.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0355"],
    address: "1071 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1282.5, 1212.2));

pub static HOME: Home = Home {
    at: [-1277.24, 1218.09, -90.2],
    floor: 25.72,
    coat: Coat {
        wall: C(0xe0ddd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4b4d51),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 0.0, 13.6, 10.8], 3.1, 0.35, Crown::Hip(5.8)),
        Part::new([0.0, 10.8, 4.6, 11.9], 2.4, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[1.9], 0.48, [0.0, 2.15]),
                sash(&[5.1, 8.5, 11.9], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(10.8), &[sash(&[6.1, 9.1, 12.1], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[1.8, 5.4, 9.0], 0.46, [0.65, 2.55])]),
        (On::Right(13.6), &[sash(&[1.8, 5.4, 9.0], 0.46, [0.65, 2.55])]),
        (On::Back(11.9), &[hole(Kind::Glazed, &[2.3], 0.45, [0.0, 2.1])]),
    ],
    porches: &[
        Porch {
            deck: [1.1, -1.1, 2.7, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([1.9, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.5, 11.9, 3.1, 13.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[1.56, 11.95], [1.56, 12.94], [3.04, 12.94], [3.04, 11.95]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[1.2, 13.2], [8.4, 13.2], [8.4, 19.2], [1.2, 19.2]])],
        paths: &[(Mat::Concrete, &[[1.9, -1.5], [1.9, -7.4]], 1.4)],
        trees: &[[-1291.5, 1209.5, 2.5, 9.6]],
        lot: &[
            [-1276.5, 1204.2],
            [-1299.1, 1204.6],
            [-1298.8, 1217.9],
            [-1276.2, 1216.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
