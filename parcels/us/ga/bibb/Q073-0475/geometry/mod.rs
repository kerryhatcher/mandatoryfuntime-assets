//! 1048 Tatnall St: a large house of 1915 under a wide hip roof with cross gables, with a car park at its side.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0475"],
    address: "1048 Tatnall St",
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

crate::home_detail!(Vec2::new(-1075.7, 1202.7));

pub static HOME: Home = Home {
    at: [-1084.90, 1194.25, 88.7],
    floor: 35.08,
    coat: Coat {
        wall: C(0xe9e4d6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x807f7c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.0, 16.4, 16.5], 3.7, 0.35, Crown::Hip(7.6)),
        Part::new([8.6, 16.5, 11.5, 18.0], 2.8, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.0),
            &[
                hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15]),
                sash(&[1.64, 4.92, 11.48, 14.76], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(16.5),
            &[sash(&[1.4, 4.2, 7.0, 12.65, 15.15], 0.46, [0.65, 2.75])],
        ),
        (
            On::Left(0.0),
            &[sash(&[2.55, 5.65, 8.75, 11.85, 14.95], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(16.4),
            &[sash(&[2.55, 5.65, 8.75, 11.85, 14.95], 0.46, [0.65, 2.75])],
        ),
        (On::Back(18.0), &[hole(Kind::Glazed, &[10.05], 0.45, [0.0, 2.1])]),
        (On::Left(8.6), &[sash(&[17.25], 0.46, [0.65, 2.45])]),
        (On::Right(11.5), &[sash(&[17.25], 0.46, [0.65, 2.45])]),
    ],
    porches: &[
        Porch {
            deck: [5.4, -0.9, 11.4, 1.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [5.7, -0.6],
                [7.15, -0.6],
                [9.25, -0.6],
                [11.1, -0.6],
                [5.7, 0.9],
                [11.1, 0.9],
            ],
            rails: &[
                &[[5.9, -0.6], [6.95, -0.6]],
                &[[9.45, -0.6], [10.9, -0.6]],
                &[[5.7, -0.4], [5.7, 0.7]],
                &[[11.1, -0.4], [11.1, 0.7]],
            ],
            steps: &[([8.2, -0.9], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.25, 18.0, 10.85, 19.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.05, 19.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.6, 9.2],
            half: [0.5, 0.4],
            top: 8.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.6, 8.0],
            half: [0.5, 0.4],
            top: 8.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.0, 11.2],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[17.7, -2.6], [30.0, -2.6], [30.0, 24.0], [17.7, 24.0]])],
        paths: &[(Mat::RedPaver, &[[8.2, -2.4], [8.2, -3.8]], 1.4)],
        coolers: &[[7.2, 18.7]],
        trees: &[
            [-1052.0, 1212.0, 6.0, 13.6],
            [-1084.0, 1211.6, 2.0, 10.5],
            [-1051.0, 1205.0, 5.0, 9.1],
            [-1052.5, 1199.0, 3.5, 8.4],
        ],
        lot: &[
            [-1048.2, 1191.0],
            [-1085.9, 1191.1],
            [-1085.6, 1212.8],
            [-1047.9, 1212.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
