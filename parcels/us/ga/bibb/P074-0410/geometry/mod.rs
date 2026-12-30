//! 1639 Rembert Ave: a long narrow house of 1890 in pale grey boards on a dark base, with a flat porch and three raised beds in a row behind.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0410"],
    address: "1639 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale boards, dark base, tall narrow windows with dark frames on the east side",
            known: Known::Seen,
            from: "Edge of a photo of 1621, looked at only",
        },
        Evidence {
            what: "The front with its door, windows and posts, and the back",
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

crate::home_detail!(Vec2::new(-1415.9, 1303.5));

pub static HOME: Home = Home {
    at: [-1420.96, 1313.61, -1.1],
    floor: 29.38,
    coat: Coat {
        wall: C(0xd9dcdc),
        boards: Some(0.14),
        base: C(0x4d3d42),
        trim: C(0xf1f1ec),
        shutter: C(0x2a302e),
        roof: C(0x5b5f63),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.8, 2.7, 7.75, 18.5], 7.2, 0.35, Crown::Deep(10.2))],
    walls: &[
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15]),
                sash(&[6.01], 0.46, [0.65, 2.75]),
                sash(&[4.28], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Back(18.5),
            &[
                hole(Kind::Glazed, &[6.01], 0.45, [0.0, 2.1]),
                sash(&[2.54], 0.46, [0.65, 2.75]),
                sash(&[2.54, 6.01], 0.46, [4.35, 6.3]),
                sash(&[4.28], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[4.28, 7.44, 10.6, 13.76, 16.92], 0.46, [0.65, 2.75]),
                sash(&[4.28, 7.44, 10.6, 13.76, 16.92], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Right(7.75),
            &[
                sash(&[4.28, 7.44, 10.6, 13.76, 16.92], 0.46, [0.65, 2.75]),
                sash(&[4.28, 7.44, 10.6, 13.76, 16.92], 0.46, [4.35, 6.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.0, 8.1, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.7, 0.3],
                [1.35, 0.3],
                [3.45, 0.3],
                [5.43, 0.3],
                [7.8, 0.3],
                [0.7, 2.6],
                [7.8, 2.6],
            ],
            rails: &[
                &[[3.65, 0.3], [5.23, 0.3]],
                &[[5.63, 0.3], [7.6, 0.3]],
                &[[0.7, 0.5], [0.7, 2.4]],
                &[[7.8, 0.5], [7.8, 2.4]],
            ],
            steps: &[([2.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.21, 18.5, 6.81, 19.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.01, 19.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.9, 9.0],
        half: [0.5, 0.4],
        top: 11.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.4, -1.5], [2.4, -4.65]], 1.4)],
        coolers: &[[7.6, 20.2]],
        trees: &[
            [-1410.5, 1308.0, 3.5, 12.8],
            [-1409.0, 1292.5, 3.0, 10.9],
            [-1419.5, 1289.5, 2.5, 9.6],
            [-1409.0, 1296.5, 2.0, 10.3],
        ],
        lot: &[
            [-1408.8, 1279.9],
            [-1421.2, 1280.7],
            [-1420.7, 1314.4],
            [-1408.6, 1314.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
