//! 1246 Linden Avenue: a low house under a brown roof with gables, beside a car park.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0591"],
    address: "1246 Linden Ave",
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

crate::home_detail!(Vec2::new(-1345.5, 1492.2));

pub static HOME: Home = Home {
    at: [-1353.32, 1486.42, 90.2],
    floor: 34.19,
    coat: Coat {
        wall: C(0xeae0c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a6a54),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 2.6, 13.0, 12.4], 3.7, 0.35, Crown::Hip(7.2)),
        Part::new([0.6, 12.4, 5.8, 17.0], 3.4, 0.35, Crown::Deep(5.3)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[2.15, 5.25, 8.35, 11.45], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(12.4), &[sash(&[7.6, 11.2], 0.46, [0.65, 2.75])]),
        (On::Left(0.6), &[sash(&[4.23, 7.5, 10.77], 0.46, [0.65, 2.75])]),
        (On::Right(13.0), &[sash(&[4.23, 7.5, 10.77], 0.46, [0.65, 2.75])]),
        (
            On::Back(17.0),
            &[
                hole(Kind::Glazed, &[4.5], 0.45, [0.0, 2.1]),
                sash(&[1.9], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.6), &[sash(&[14.7], 0.46, [0.65, 2.75])]),
        (On::Right(5.8), &[sash(&[14.7], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.3, 13.0, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[
                [0.9, 0.6],
                [3.85, 0.6],
                [5.95, 0.6],
                [8.05, 0.6],
                [9.75, 0.6],
                [12.7, 0.6],
                [0.9, 2.5],
                [12.7, 2.5],
            ],
            rails: &[
                &[[1.1, 0.6], [3.65, 0.6]],
                &[[4.05, 0.6], [5.75, 0.6]],
                &[[8.25, 0.6], [9.55, 0.6]],
                &[[9.95, 0.6], [12.5, 0.6]],
                &[[0.9, 0.8], [0.9, 2.3]],
                &[[12.7, 0.8], [12.7, 2.3]],
            ],
            steps: &[([7.0, 0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.7, 17.0, 5.3, 18.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.5, 18.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.0, 8.2],
        half: [0.5, 0.4],
        top: 8.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        trees: &[[-1328.5, 1499.0, 7.0, 20.9], [-1339.0, 1499.0, 4.5, 17.5]],
        lot: &[
            [-1314.3, 1483.7],
            [-1353.7, 1484.0],
            [-1353.7, 1499.7],
            [-1324.8, 1500.0],
            [-1324.7, 1486.5],
            [-1314.2, 1486.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
