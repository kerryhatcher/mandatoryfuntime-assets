//! 1048 Walnut Street: a low house of 1910 under a dark hip roof with two brick chimneys.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0197"],
    address: "1048 Walnut St",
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

crate::home_detail!(Vec2::new(-838.7, -181.1));

pub static HOME: Home = Home {
    at: [-833.40, -190.28, 179.8],
    floor: 29.20,
    coat: Coat {
        wall: C(0xe0dccb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55585c),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.1, 2.6, 10.3, 18.75], 3.3, 0.35, Crown::Hip(6.2))],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[5.2], 0.48, [0.0, 2.15]),
                sash(&[1.8, 8.6], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(18.75),
            &[
                hole(Kind::Glazed, &[5.2], 0.45, [0.0, 2.1]),
                sash(&[1.8, 8.6], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.1),
            &[sash(&[4.21, 7.45, 10.67, 13.9, 17.14], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(10.3),
            &[sash(&[4.21, 7.45, 10.67, 13.9, 17.14], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.1, 10.3, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.4, 0.4],
                [2.8, 0.4],
                [4.15, 0.4],
                [6.25, 0.4],
                [7.6, 0.4],
                [10.0, 0.4],
                [0.4, 2.5],
                [10.0, 2.5],
            ],
            rails: &[
                &[[0.6, 0.4], [2.6, 0.4]],
                &[[3.0, 0.4], [3.95, 0.4]],
                &[[6.45, 0.4], [7.4, 0.4]],
                &[[7.8, 0.4], [9.8, 0.4]],
                &[[0.4, 0.6], [0.4, 2.3]],
                &[[10.0, 0.6], [10.0, 2.3]],
            ],
            steps: &[([5.2, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.4, 18.75, 6.0, 19.85],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.2, 19.85], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.2, 8.4],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.7, 8.4],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.2, -1.4], [5.2, -14.8]], 1.4)],
        trees: &[
            [-844.5, -199.0, 7.0, 15.8],
            [-848.0, -169.0, 6.5, 15.4],
            [-849.5, -177.5, 6.0, 14.5],
            [-836.0, -169.0, 1.5, 13.6],
            [-847.0, -188.5, 5.8, 11.0],
            [-848.5, -184.0, 5.0, 9.9],
            [-841.5, -170.0, 2.0, 10.1],
        ],
        lot: &[
            [-834.2, -204.8],
            [-849.6, -205.3],
            [-850.6, -180.5],
            [-851.1, -159.3],
            [-834.2, -158.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
