//! 1030 Tatnall St: a long house of 1910 with a gable over its porch and two brick chimneys, now flats.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0474"],
    address: "1030 Tatnall St",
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

crate::home_detail!(Vec2::new(-1074.0, 1184.7));

pub static HOME: Home = Home {
    at: [-1083.54, 1178.54, 91.2],
    floor: 34.49,
    coat: Coat {
        wall: C(0xe3dccb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7d7c79),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.8, 3.8, 10.9, 17.1], 3.68, 0.02, Crown::Bare),
        Part::new([0.8, 1.2, 10.9, 17.1], 3.7, 0.35, Crown::Hip(6.6)).on(3.3),
        Part::new([4.6, 1.25, 8.0, 7.0], 4.4, 0.25, Crown::Deep(6.0)).on(3.7),
    ],
    walls: &[
        (
            On::Front(3.8),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[2.48, 9.22], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(17.1),
            &[
                hole(Kind::Glazed, &[5.85], 0.45, [0.0, 2.1]),
                sash(&[2.48, 9.22], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.8), &[sash(&[5.46, 8.79, 12.11, 15.44], 0.46, [0.65, 2.75])]),
        (
            On::Right(10.9),
            &[sash(&[5.46, 8.79, 12.11, 15.44], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 1.2, 10.9, 3.8],
            y: [-0.06, 3.3],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[
                [1.1, 1.5],
                [3.48, 1.5],
                [6.05, 1.5],
                [8.22, 1.5],
                [10.6, 1.5],
                [1.1, 3.7],
                [10.6, 3.7],
            ],
            rails: &[
                &[[1.3, 1.5], [3.28, 1.5]],
                &[[6.25, 1.5], [8.02, 1.5]],
                &[[8.42, 1.5], [10.4, 1.5]],
                &[[1.1, 1.7], [1.1, 3.5]],
                &[[10.6, 1.7], [10.6, 3.5]],
            ],
            steps: &[([5.0, 1.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.05, 17.1, 6.65, 18.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.85, 18.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.0, 8.6],
            half: [0.5, 0.4],
            top: 6.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.4, 8.4],
            half: [0.5, 0.4],
            top: 6.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.0, -0.3], [5.0, -4.95]], 1.4)],
        trees: &[
            [-1085.5, 1187.5, 2.0, 15.1],
            [-1053.0, 1186.5, 3.0, 12.5],
            [-1080.5, 1190.5, 2.0, 9.8],
            [-1049.0, 1187.5, 2.5, 10.2],
        ],
        lot: &[
            [-1048.4, 1180.2],
            [-1086.1, 1180.8],
            [-1085.9, 1191.1],
            [-1048.2, 1191.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
