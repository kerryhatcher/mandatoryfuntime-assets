//! 1385 Oglethorpe St: a low building of 1964 under a flat roof with a pale edge, with car parks before and behind it. Offices, as far as anybody could tell.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0476"],
    address: "1385 Oglethorpe St",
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

crate::home_detail!(Vec2::new(-1070.4, 1233.0));

pub static HOME: Home = Home {
    at: [-1083.99, 1240.91, -0.3],
    floor: 34.49,
    coat: Coat {
        wall: C(0xd9d2c2),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xefece4),
        shutter: C(0x2a302e),
        roof: C(0x8f9193),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 0.5, 26.7, 15.2], 3.1, 0.1, Crown::Flat(0.0))],
    walls: &[
        (
            On::Front(0.5),
            &[
                hole(Kind::Glazed, &[13.4], 0.48, [0.0, 2.15]),
                sash(
                    &[1.48, 4.45, 7.42, 10.38, 16.32, 19.28, 22.25, 25.22],
                    0.46,
                    [0.65, 2.55],
                ),
            ],
        ),
        (
            On::Back(15.2),
            &[
                hole(Kind::Glazed, &[13.35], 0.45, [0.0, 2.1]),
                sash(
                    &[1.48, 4.45, 7.42, 10.38, 16.32, 19.28, 22.25, 25.22],
                    0.46,
                    [0.65, 2.55],
                ),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[1.97, 4.91, 7.85, 10.79, 13.73], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(26.7),
            &[sash(&[1.97, 4.91, 7.85, 10.79, 13.73], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.6, -0.6, 14.2, 0.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.4, -0.6], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.55, 15.2, 14.15, 16.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.35, 16.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[0.0, -9.0], [26.0, -9.0], [26.0, -0.6], [0.0, -0.6]])],
        paths: &[
            (Mat::WhitePaint, &[[1.0, -1.0], [2.6, -5.6]], 0.1),
            (Mat::WhitePaint, &[[3.67, -1.0], [5.27, -5.6]], 0.1),
            (Mat::WhitePaint, &[[6.33, -1.0], [7.93, -5.6]], 0.1),
            (Mat::WhitePaint, &[[9.0, -1.0], [10.6, -5.6]], 0.1),
            (Mat::WhitePaint, &[[11.67, -1.0], [13.27, -5.6]], 0.1),
            (Mat::WhitePaint, &[[14.33, -1.0], [15.93, -5.6]], 0.1),
            (Mat::WhitePaint, &[[17.0, -1.0], [18.6, -5.6]], 0.1),
            (Mat::WhitePaint, &[[19.67, -1.0], [21.27, -5.6]], 0.1),
            (Mat::WhitePaint, &[[22.33, -1.0], [23.93, -5.6]], 0.1),
            (Mat::WhitePaint, &[[25.0, -1.0], [26.6, -5.6]], 0.1),
        ],
        shrubs: &[
            ([-0.9, 2.6], 0.6, 1.1, Mat::DarkLeaf),
            ([-0.9, 5.0], 0.6, 1.1, Mat::DarkLeaf),
            ([-0.9, 7.4], 0.6, 1.1, Mat::DarkLeaf),
        ],
        lot: &[
            [-1053.8, 1212.6],
            [-1085.6, 1212.8],
            [-1085.0, 1245.9],
            [-1053.7, 1245.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
