//! 1649 Lawton Avenue: a wide low house under three brown gables side by side, with a porch across its front.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0433"],
    address: "1649 Lawton Ave",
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

crate::home_detail!(Vec2::new(-1424.6, 1402.5));

pub static HOME: Home = Home {
    at: [-1432.01, 1410.13, -1.7],
    floor: 31.69,
    coat: Coat {
        wall: C(0xe3dac2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a6248),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.29, 2.2, 12.74, 12.7], 3.6, 0.35, Crown::Wide(6.0)),
        Part::new([0.29, 12.7, 12.74, 14.8], 2.3, 0.35, Crown::Shed(On::Front(0.0), 3.2)),
        Part::new([9.8, 29.72, 13.07, 33.74], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.2),
            &[
                hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15]),
                sash(&[1.85, 4.96, 11.18], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.29),
            &[
                sash(&[3.95, 7.45, 10.95], 0.46, [0.65, 2.75]),
                sash(&[7.45], 0.36, [3.95, 4.92]),
            ],
        ),
        (
            On::Right(12.74),
            &[
                sash(&[3.95, 7.45, 10.95], 0.46, [0.65, 2.75]),
                sash(&[7.45], 0.36, [3.95, 4.92]),
            ],
        ),
        (
            On::Back(14.8),
            &[
                hole(Kind::Glazed, &[8.07], 0.45, [0.0, 2.1]),
                sash(&[1.85, 4.96, 11.18], 0.42, [0.65, 1.95]),
            ],
        ),
        (On::Left(0.29), &[sash(&[13.75], 0.42, [0.65, 1.95])]),
        (On::Right(12.74), &[sash(&[13.75], 0.42, [0.65, 1.95])]),
        (On::Front(29.72), &[hole(Kind::Garage, &[11.44], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.29, 0.0, 12.74, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.59, 0.3],
                [3.55, 0.3],
                [6.15, 0.3],
                [8.25, 0.3],
                [9.48, 0.3],
                [12.44, 0.3],
                [0.59, 2.1],
                [12.44, 2.1],
            ],
            rails: &[
                &[[0.79, 0.3], [3.35, 0.3]],
                &[[3.75, 0.3], [5.95, 0.3]],
                &[[8.45, 0.3], [9.28, 0.3]],
                &[[9.68, 0.3], [12.24, 0.3]],
                &[[0.59, 0.5], [0.59, 1.9]],
                &[[12.44, 0.5], [12.44, 1.9]],
            ],
            steps: &[([7.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.27, 14.8, 8.87, 15.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.07, 15.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.2, -1.5], [7.2, -5.9]], 1.4)],
        coolers: &[[3.5, 15.6]],
        trees: &[
            [-1430.5, 1376.5, 7.0, 22.0],
            [-1418.0, 1390.0, 3.5, 13.7],
            [-1429.5, 1392.0, 4.0, 10.9],
            [-1432.5, 1392.0, 2.5, 10.3],
        ],
        lot: &[
            [-1418.0, 1375.1],
            [-1433.8, 1375.2],
            [-1432.9, 1411.9],
            [-1417.7, 1411.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
