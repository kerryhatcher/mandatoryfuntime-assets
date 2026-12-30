//! 1176 Linden Avenue: a narrow house of two storeys under a dark roof with gables.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0381"],
    address: "1176 Linden Ave",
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

crate::home_detail!(Vec2::new(-1345.4, 1366.6));

pub static HOME: Home = Home {
    at: [-1355.08, 1362.07, 90.1],
    floor: 33.10,
    coat: Coat {
        wall: C(0xd2d6d6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x46494d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.4, 9.16, 13.9], 7.0, 0.35, Crown::Hip(10.3)),
        Part::new([0.0, 13.9, 9.16, 15.75], 3.6, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([-1.0, 19.86, 2.0, 23.82], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15]),
                sash(&[4.58, 7.63], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.84, 6.71, 9.59, 12.46], 0.46, [0.65, 2.75]),
                sash(&[3.84, 6.71, 9.59, 12.46], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(9.16),
            &[
                sash(&[3.84, 6.71, 9.59, 12.46], 0.46, [0.65, 2.75]),
                sash(&[3.84, 6.71, 9.59, 12.46], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(15.75),
            &[
                hole(Kind::Glazed, &[4.58], 0.45, [0.0, 2.1]),
                sash(&[1.53, 7.63], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.0), &[sash(&[14.82], 0.46, [0.65, 2.75])]),
        (On::Right(9.16), &[sash(&[14.82], 0.46, [0.65, 2.75])]),
        (On::Front(19.86), &[hole(Kind::Garage, &[0.5], 1.25, [-1.31, 0.84])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.2, 9.16, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[
                [0.3, 0.5],
                [1.35, 0.5],
                [3.45, 0.5],
                [6.01, 0.5],
                [8.86, 0.5],
                [0.3, 2.3],
                [8.86, 2.3],
            ],
            rails: &[
                &[[0.5, 0.5], [1.15, 0.5]],
                &[[3.65, 0.5], [5.81, 0.5]],
                &[[6.21, 0.5], [8.66, 0.5]],
                &[[0.3, 0.7], [0.3, 2.1]],
                &[[8.86, 0.7], [8.86, 2.1]],
            ],
            steps: &[([2.4, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.78, 15.75, 5.38, 16.85],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.58, 16.85], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[1.0, 17.2], [9.0, 17.2], [9.0, 25.0], [1.0, 25.0]])],
        trees: &[
            [-1349.0, 1373.5, 2.5, 13.4],
            [-1332.1, 1371.5, 3.5, 12.2],
            [-1329.5, 1372.5, 3.0, 10.9],
            [-1338.0, 1365.6, 2.0, 11.3],
            [-1345.5, 1359.5, 2.0, 8.8],
        ],
        lot: &[
            [-1329.7, 1357.3],
            [-1356.0, 1358.4],
            [-1355.9, 1374.2],
            [-1329.1, 1373.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
