//! 1039 Walnut Street: a low house of 1900 under a blue-grey hip roof with a gable at the front.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0061"],
    address: "1039 Walnut St",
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

crate::home_detail!(Vec2::new(-811.8, -237.3));

pub static HOME: Home = Home {
    at: [-819.21, -226.76, -0.8],
    floor: 20.78,
    coat: Coat {
        wall: C(0xd3d9d9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7f8790),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.05, 3.1, 12.86, 19.0], 3.2, 0.35, Crown::Hip(6.1)),
        Part::new([5.62, 19.0, 9.64, 20.51], 2.7, 0.12, Crown::Flat(0.0)),
        Part::new([4.6, 0.9, 9.9, 8.0], 3.22, 0.3, Crown::Deep(5.6)).on(2.82),
    ],
    walls: &[
        (
            On::Front(3.1),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[4.68, 11.22], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(19.0), &[sash(&[4.25, 11.25], 0.46, [0.65, 2.55])]),
        (
            On::Left(3.05),
            &[sash(&[4.69, 7.87, 11.05, 14.23, 17.41], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(12.86),
            &[sash(&[4.69, 7.87, 11.05, 14.23, 17.41], 0.46, [0.65, 2.55])],
        ),
        (On::Back(20.51), &[hole(Kind::Glazed, &[7.63], 0.45, [0.0, 2.1])]),
        (On::Left(5.62), &[sash(&[19.76], 0.46, [0.65, 2.35])]),
        (On::Right(9.64), &[sash(&[19.76], 0.46, [0.65, 2.35])]),
    ],
    porches: &[
        Porch {
            deck: [3.05, 1.01, 12.86, 3.1],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [3.35, 1.31],
                [5.95, 1.31],
                [8.05, 1.31],
                [9.49, 1.31],
                [12.56, 1.31],
                [3.35, 3.0],
                [12.56, 3.0],
            ],
            rails: &[
                &[[3.55, 1.31], [5.75, 1.31]],
                &[[8.25, 1.31], [9.29, 1.31]],
                &[[9.69, 1.31], [12.36, 1.31]],
                &[[3.35, 1.51], [3.35, 2.8]],
                &[[12.56, 1.51], [12.56, 2.8]],
            ],
            steps: &[([7.0, 1.01], On::Front(0.0), 2.2, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.83, 20.51, 8.43, 21.61],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.63, 21.61], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [10.7, 10.0],
            half: [0.5, 0.4],
            top: 6.9,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.4, 12.8],
            half: [0.5, 0.4],
            top: 6.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -0.49], [7.0, -6.89]], 1.4)],
        trees: &[[-817.0, -262.5, 6.5, 13.8]],
        lot: &[
            [-804.1, -292.2],
            [-810.6, -292.1],
            [-810.7, -275.1],
            [-819.3, -275.2],
            [-819.4, -265.6],
            [-823.4, -265.6],
            [-823.2, -248.9],
            [-823.3, -226.3],
            [-804.4, -226.2],
            [-804.5, -263.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
