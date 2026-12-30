//! 1560 Lawton Avenue: a house of two storeys under a hip roof, with a porch that turns one corner.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0588"],
    address: "1560 Lawton Ave",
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

crate::home_detail!(Vec2::new(-1333.0, 1442.6));

pub static HOME: Home = Home {
    at: [-1328.10, 1432.99, 179.2],
    floor: 34.41,
    coat: Coat {
        wall: C(0xd9d5c6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a7c7e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.57, 2.95, 8.27, 13.7], 7.3, 0.35, Crown::Hip(10.7)),
        Part::new([1.45, 13.7, 9.8, 18.6], 3.4, 0.35, Crown::Hip(5.2)),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[2.2], 0.48, [0.0, 2.15]),
                sash(&[6.34], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(13.7), &[sash(&[2.5, 6.34], 0.46, [4.4, 6.35])]),
        (
            On::Left(0.57),
            &[
                sash(&[4.74, 8.32, 11.91], 0.46, [0.65, 2.75]),
                sash(&[4.74, 8.32, 11.91], 0.46, [4.4, 6.35]),
            ],
        ),
        (
            On::Right(8.27),
            &[
                sash(&[4.74, 8.32, 11.91], 0.46, [0.65, 2.75]),
                sash(&[9.84, 12.41], 0.46, [4.4, 6.35]),
            ],
        ),
        (On::Front(13.7), &[sash(&[9.03], 0.46, [0.65, 2.75])]),
        (
            On::Back(18.6),
            &[
                hole(Kind::Glazed, &[5.63], 0.45, [0.0, 2.1]),
                sash(&[2.84, 8.41], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(1.45), &[sash(&[14.93, 17.38], 0.46, [0.65, 2.75])]),
        (On::Right(9.8), &[sash(&[14.93, 17.38], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.57, 0.0, 9.77, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [0.87, 0.3],
                [3.74, 0.3],
                [6.6, 0.3],
                [9.47, 0.3],
                [0.87, 2.85],
                [9.47, 2.85],
            ],
            rails: &[
                &[[3.94, 0.3], [6.4, 0.3]],
                &[[6.8, 0.3], [9.27, 0.3]],
                &[[0.87, 0.5], [0.87, 2.65]],
                &[[9.47, 0.5], [9.47, 2.65]],
            ],
            steps: &[([2.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.27, 2.95, 9.77, 8.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[9.47, 3.25], [9.47, 5.88], [9.47, 8.5], [8.57, 8.3]],
            rails: &[
                &[[9.47, 3.45], [9.47, 5.68]],
                &[[9.47, 6.08], [9.47, 8.3]],
                &[[8.77, 8.3], [9.27, 8.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.83, 18.6, 6.43, 19.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.63, 19.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.4, 8.8],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.2, -1.5], [2.2, -4.4]], 1.4)],
        trees: &[
            [-1327.0, 1466.5, 3.5, 21.3],
            [-1327.5, 1460.0, 5.0, 21.1],
            [-1338.0, 1456.5, 6.0, 18.8],
            [-1328.0, 1452.5, 2.5, 10.3],
        ],
        lot: &[
            [-1323.2, 1434.7],
            [-1339.3, 1434.7],
            [-1338.3, 1468.5],
            [-1322.8, 1468.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
