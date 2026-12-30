//! 966 Tatnall St: a broad raised cottage of 1859 under one hip roof, with a flat porch in the middle and a half-round landing before it.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0471"],
    address: "966 Tatnall St",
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

crate::home_detail!(Vec2::new(-1075.4, 1122.2));

pub static HOME: Home = Home {
    at: [-1084.68, 1114.24, 90.1],
    floor: 32.45,
    coat: Coat {
        wall: C(0xeae6da),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2c3a34),
        roof: C(0x77787a),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 2.0, 14.7, 17.4], 4.0, 0.35, Crown::Hip(8.4))],
    walls: &[
        (
            On::Front(2.0),
            &[
                hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15]),
                sash(&[1.47, 4.41, 10.29, 13.23], 0.46, [0.65, 2.75])
                    .panes([3, 3])
                    .shutters(),
            ],
        ),
        (
            On::Back(17.4),
            &[
                hole(Kind::Glazed, &[7.35], 0.45, [0.0, 2.1]),
                sash(&[1.47, 4.41, 10.29, 13.23], 0.46, [0.65, 2.75]).panes([3, 3]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[3.54, 6.62, 9.7, 12.78, 15.86], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (
            On::Right(14.7),
            &[sash(&[3.54, 6.62, 9.7, 12.78, 15.86], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.1, 0.0, 10.3, 2.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[
                [3.4, 0.3],
                [6.15, 0.3],
                [8.25, 0.3],
                [10.0, 0.3],
                [3.4, 1.9],
                [10.0, 1.9],
            ],
            rails: &[
                &[[3.6, 0.3], [5.95, 0.3]],
                &[[8.45, 0.3], [9.8, 0.3]],
                &[[3.4, 0.5], [3.4, 1.7]],
                &[[10.0, 0.5], [10.0, 1.7]],
            ],
            steps: &[([7.2, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.55, 17.4, 8.15, 18.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.35, 18.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.2, -1.5], [7.2, -4.9]], 1.4)],
        trees: &[
            [-1071.0, 1131.0, 4.5, 20.3],
            [-1088.0, 1130.5, 6.0, 19.3],
            [-1050.0, 1120.0, 4.5, 12.2],
        ],
        lot: &[
            [-1051.8, 1113.9],
            [-1089.7, 1114.8],
            [-1089.5, 1131.0],
            [-1081.1, 1131.2],
            [-1048.6, 1130.8],
            [-1049.2, 1113.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
