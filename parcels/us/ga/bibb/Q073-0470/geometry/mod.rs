//! 948 Tatnall St: a deep house of 1900 under a tall hip roof with a small gable over its porch.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0470"],
    address: "948 Tatnall St",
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

crate::home_detail!(Vec2::new(-1074.5, 1106.9));

pub static HOME: Home = Home {
    at: [-1085.79, 1101.29, 89.9],
    floor: 31.75,
    coat: Coat {
        wall: C(0xe6e0cf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7b7a77),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 4.0, 10.4, 20.6], 3.58, 0.02, Crown::Bare),
        Part::new([0.4, 1.4, 10.4, 20.6], 3.6, 0.35, Crown::Hip(7.2)).on(3.2),
        Part::new([0.4, 20.6, 7.8, 22.8], 2.6, 0.35, Crown::Shed(On::Back(0.0), 3.2)),
        Part::new([4.2, 1.45, 7.4, 8.0], 4.3, 0.25, Crown::Deep(6.3)).on(3.7),
    ],
    walls: &[
        (
            On::Front(4.0),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.07, 5.4, 8.73], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(20.6), &[sash(&[9.1], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.4),
            &[sash(&[5.66, 8.98, 12.3, 15.62, 18.94], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(10.4),
            &[sash(&[5.66, 8.98, 12.3, 15.62, 18.94], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[5.95], 0.45, [0.0, 2.1]),
                sash(&[2.25], 0.42, [0.65, 2.25]),
            ],
        ),
        (On::Left(0.4), &[sash(&[21.7], 0.42, [0.65, 2.25])]),
        (On::Right(7.8), &[sash(&[21.7], 0.42, [0.65, 2.25])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 1.4, 10.4, 4.0],
            y: [-0.06, 3.2],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[
                [0.7, 1.7],
                [3.83, 1.7],
                [6.97, 1.7],
                [10.1, 1.7],
                [0.7, 3.9],
                [10.1, 3.9],
            ],
            rails: &[
                &[[0.9, 1.7], [3.63, 1.7]],
                &[[4.03, 1.7], [6.77, 1.7]],
                &[[0.7, 1.9], [0.7, 3.7]],
                &[[10.1, 1.9], [10.1, 3.7]],
            ],
            steps: &[([8.6, 1.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.15, 22.8, 6.75, 23.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.95, 23.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.6, -0.1], [8.6, -4.0]], 1.4)],
        trees: &[
            [-1087.0, 1112.5, 2.5, 18.2],
            [-1080.5, 1113.0, 2.0, 15.0],
            [-1074.0, 1113.0, 2.0, 14.6],
        ],
        lot: &[
            [-1051.8, 1100.1],
            [-1089.9, 1101.1],
            [-1089.7, 1114.8],
            [-1051.8, 1113.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
