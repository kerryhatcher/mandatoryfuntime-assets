//! 983 Walnut Street: a low blue house with its gable to the street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0078"],
    address: "983 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue boards",
            known: Known::Seen,
            from: "Edge of a photo in a county planning packet of 2024",
        },
        Evidence {
            what: "Windows, doors and the posts of the porch, which are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-662.0, -237.5));

pub static HOME: Home = Home {
    at: [-666.40, -227.58, -0.4],
    floor: 14.10,
    coat: Coat {
        wall: C(0x4b7ba6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a7464),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.6, 9.72, 19.65], 2.7, 0.35, Crown::Deep(5.6)),
        Part::new([4.61, 19.65, 9.11, 22.69], 2.2, 0.35, Crown::Shed(On::Front(0.0), 3.6)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[1.62, 8.1], 0.46, [0.65, 2.35]),
                sash(&[4.86], 0.36, [3.05, 4.15]),
            ],
        ),
        (
            On::Back(19.65),
            &[sash(&[2.2], 0.46, [0.65, 2.35]), sash(&[4.86], 0.36, [3.05, 4.15])],
        ),
        (
            On::Left(0.0),
            &[sash(&[4.3, 7.71, 11.12, 14.53, 17.95], 0.46, [0.65, 2.35])],
        ),
        (
            On::Right(9.72),
            &[sash(&[4.3, 7.71, 11.12, 14.53, 17.95], 0.46, [0.65, 2.35])],
        ),
        (On::Back(22.69), &[hole(Kind::Glazed, &[6.86], 0.45, [0.0, 2.1])]),
        (On::Left(4.61), &[sash(&[21.17], 0.42, [0.65, 1.85])]),
        (On::Right(9.11), &[sash(&[21.17], 0.42, [0.65, 1.85])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.1, 9.72, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.3, 0.4],
                [3.34, 0.4],
                [6.38, 0.4],
                [9.42, 0.4],
                [0.3, 2.5],
                [9.42, 2.5],
            ],
            rails: &[
                &[[0.5, 0.4], [3.14, 0.4]],
                &[[6.58, 0.4], [9.22, 0.4]],
                &[[0.3, 0.6], [0.3, 2.3]],
                &[[9.42, 0.6], [9.42, 2.3]],
            ],
            steps: &[([5.0, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.06, 22.69, 7.66, 23.79],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.86, 23.79], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.1, 5.4],
        half: [0.5, 0.4],
        top: 6.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -1.4], [5.0, -8.05]], 1.4)],
        trees: &[
            [-662.5, -257.0, 4.5, 13.4],
            [-665.5, -253.0, 2.5, 13.6],
            [-662.5, -261.5, 2.0, 11.1],
        ],
        lot: &[
            [-658.1, -262.6],
            [-668.7, -262.8],
            [-668.5, -243.6],
            [-667.9, -226.1],
            [-658.1, -226.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
