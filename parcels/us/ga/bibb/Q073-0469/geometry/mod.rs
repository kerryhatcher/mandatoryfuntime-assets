//! 930 Tatnall St: a long low house with a steep hip roof and a narrow porch in front.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0469"],
    address: "930 Tatnall St",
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

crate::home_detail!(Vec2::new(-1074.0, 1095.4));

pub static HOME: Home = Home {
    at: [-1085.09, 1091.69, 89.5],
    floor: 30.69,
    coat: Coat {
        wall: C(0xd8ddd6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x85837f),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 2.4, 8.1, 21.1], 3.4, 0.35, Crown::Hip(6.3))],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[1.35, 4.05, 6.75], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(21.1),
            &[
                hole(Kind::Glazed, &[4.05], 0.45, [0.0, 2.1]),
                sash(&[1.35, 6.75], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[3.96, 7.08, 10.19, 13.31, 16.43, 19.54], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(8.1),
            &[sash(&[3.96, 7.08, 10.19, 13.31, 16.43, 19.54], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.0, 7.6, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.8, 0.3], [4.05, 0.3], [7.3, 0.3], [0.8, 2.3], [7.3, 2.3]],
            rails: &[
                &[[1.0, 0.3], [3.85, 0.3]],
                &[[0.8, 0.5], [0.8, 2.1]],
                &[[7.3, 0.5], [7.3, 2.1]],
            ],
            steps: &[([5.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.25, 21.1, 4.85, 22.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.05, 22.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.4, -1.5], [5.4, -5.15]], 1.4)],
        shrubs: &[([8.8, -1.1], 0.5, 1.11, Mat::DarkLeaf)],
        trees: &[
            [-1089.5, 1093.5, 3.0, 12.6],
            [-1054.5, 1091.0, 4.0, 5.7],
            [-1088.0, 1099.5, 2.0, 6.0],
        ],
        lot: &[
            [-1051.8, 1089.2],
            [-1090.0, 1090.8],
            [-1089.9, 1101.1],
            [-1051.8, 1100.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
