//! 1675 Lawton Avenue: a house under a tall hip roof with gables and two wings behind.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0431"],
    address: "1675 Lawton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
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

crate::home_detail!(Vec2::new(-1455.1, 1398.6));

pub static HOME: Home = Home {
    at: [-1463.06, 1409.31, -0.1],
    floor: 30.98,
    coat: Coat {
        wall: C(0xe2dcc8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8d9090),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.65, 2.0, 13.45, 15.0], 4.2, 0.35, Crown::Hip(9.0)),
        Part::new([1.8, 15.0, 7.76, 21.3], 4.0, 0.35, Crown::Deep(7.2)),
        Part::new([9.42, 15.0, 13.45, 19.6], 3.2, 0.35, Crown::Deep(4.8)),
    ],
    walls: &[
        (
            On::Front(2.0),
            &[
                hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15]),
                sash(&[2.25, 5.45, 11.85], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(15.0), &[sash(&[8.45], 0.46, [0.65, 2.75])]),
        (On::Left(0.65), &[sash(&[3.62, 6.88, 10.12, 13.38], 0.46, [0.65, 2.75])]),
        (
            On::Right(13.45),
            &[sash(&[3.62, 6.88, 10.12, 13.38], 0.46, [0.65, 2.75])],
        ),
        (On::Front(15.0), &[sash(&[4.78], 0.36, [4.35, 5.45])]),
        (
            On::Back(21.3),
            &[
                hole(Kind::Glazed, &[6.27], 0.45, [0.0, 2.1]),
                sash(&[3.29], 0.46, [0.65, 2.75]),
                sash(&[4.78], 0.36, [4.35, 5.45]),
            ],
        ),
        (On::Left(1.8), &[sash(&[16.57, 19.73], 0.46, [0.65, 2.75])]),
        (On::Right(7.76), &[sash(&[16.57, 19.73], 0.46, [0.65, 2.75])]),
        (On::Back(19.6), &[sash(&[11.43], 0.46, [0.65, 2.55])]),
        (On::Left(9.42), &[sash(&[17.3], 0.46, [0.65, 2.55])]),
        (On::Right(13.45), &[sash(&[17.3], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [5.9, 0.0, 13.1, 2.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[[6.2, 0.3], [9.5, 0.3], [12.8, 0.3], [6.2, 1.9], [12.8, 1.9]],
            rails: &[
                &[[9.7, 0.3], [12.6, 0.3]],
                &[[6.2, 0.5], [6.2, 1.7]],
                &[[12.8, 0.5], [12.8, 1.7]],
            ],
            steps: &[([8.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.47, 21.3, 7.07, 22.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.27, 22.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.9, 9.1],
            half: [0.5, 0.4],
            top: 10.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.4, 7.1],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.2, -1.5], [8.2, -6.9]], 1.4)],
        shrubs: &[([2.2, -1.1], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[
            [-1451.5, 1381.5, 7.0, 15.5],
            [-1450.5, 1375.5, 7.0, 15.4],
            [-1451.5, 1387.5, 2.0, 15.3],
            [-1463.0, 1412.0, 3.0, 13.6],
        ],
        lot: &[
            [-1448.8, 1375.2],
            [-1464.7, 1375.3],
            [-1463.3, 1412.0],
            [-1448.5, 1412.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
