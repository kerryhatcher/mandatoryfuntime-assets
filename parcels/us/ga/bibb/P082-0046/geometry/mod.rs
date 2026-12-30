//! 1571 Coleman Avenue: a square house of two storeys, now flats, with a porch across its front.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0046"],
    address: "1571 Coleman Ave",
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

crate::home_detail!(Vec2::new(-1329.9, 1558.4));

pub static HOME: Home = Home {
    at: [-1335.71, 1565.92, -0.9],
    floor: 35.43,
    coat: Coat {
        wall: C(0xe4dcc6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8b8378),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.74, 2.95, 10.1, 15.1], 6.6, 0.35, Crown::Hip(9.4))],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[3.1], 0.48, [0.0, 2.15]),
                sash(&[5.42, 8.54], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(15.1),
            &[
                hole(Kind::Glazed, &[5.42], 0.45, [0.0, 2.1]),
                sash(&[2.3, 8.54], 0.46, [0.65, 2.55]),
                sash(&[2.3, 5.42, 8.54], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Left(0.74),
            &[
                sash(&[4.47, 7.51, 10.54, 13.58], 0.46, [0.65, 2.55]),
                sash(&[4.47, 7.51, 10.54, 13.58], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(10.1),
            &[
                sash(&[4.47, 7.51, 10.54, 13.58], 0.46, [0.65, 2.55]),
                sash(&[4.47, 7.51, 10.54, 13.58], 0.46, [4.05, 5.8]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.74, 0.0, 10.1, 2.95],
            y: [-0.06, 2.33],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(3.71),
            post: Post::Square(0.2),
            posts: &[
                [1.04, 0.3],
                [2.05, 0.3],
                [4.15, 0.3],
                [6.88, 0.3],
                [9.8, 0.3],
                [1.04, 2.85],
                [9.8, 2.85],
            ],
            rails: &[
                &[[1.24, 0.3], [1.85, 0.3]],
                &[[4.35, 0.3], [6.68, 0.3]],
                &[[7.08, 0.3], [9.6, 0.3]],
                &[[1.04, 0.5], [1.04, 2.65]],
                &[[9.8, 0.5], [9.8, 2.65]],
            ],
            steps: &[([3.1, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.62, 15.1, 6.22, 16.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.42, 16.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.4, 5.2],
        half: [0.5, 0.4],
        top: 10.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.1, -1.5], [3.1, -6.9]], 1.4)],
        trees: &[
            [-1333.0, 1546.5, 6.8, 26.3],
            [-1328.0, 1542.5, 7.0, 24.3],
            [-1331.5, 1536.0, 7.0, 23.6],
        ],
        lot: &[
            [-1322.1, 1532.1],
            [-1335.7, 1532.3],
            [-1334.4, 1570.2],
            [-1321.8, 1570.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
