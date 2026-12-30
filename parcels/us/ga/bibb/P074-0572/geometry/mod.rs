//! 1259 Linden Avenue: a wide low cottage of the early 1890s with a large hipped dormer and a porch on paired posts, and a workshop behind.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0572"],
    address: "1259 Linden Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Grey-tan walls, white trim, dormer with louvres, porch with paired posts and rail, brick steps, dark double door, shrubs and walk",
            known: Known::Seen,
            from: "Photo of 2015, from before a fire and its repair in 2016",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1409.9, 1507.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1384.8, 1509.1));

pub static HOME: Home = Home {
    at: [-1373.38, 1514.19, -90.6],
    floor: 35.18,
    coat: Coat {
        wall: C(0xb9b6a6),
        boards: Some(0.14),
        base: C(0x3d4040),
        trim: C(0xf3f2ec),
        shutter: C(0x2a302e),
        roof: C(0x8a8d8e),
        door: C(0x3a2520),
    },
    parts: &[
        Part::new([0.0, 3.4, 12.48, 24.3], 3.1, 0.35, Crown::Hip(7.1)),
        Part::new([1.2, 31.3, 13.0, 41.2], 3.6, 0.35, Crown::Wide(5.6)),
        Part::new([5.0, 4.6, 8.2, 9.0], 6.3, 0.4, Crown::Hip(7.4)).on(3.6),
    ],
    walls: &[
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[1.56, 7.8, 10.92], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(24.3), &[sash(&[1.56, 4.68, 7.8, 10.92], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.0),
            &[sash(
                &[4.89, 7.88, 10.86, 13.85, 16.84, 19.82, 22.81],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (
            On::Right(12.48),
            &[sash(
                &[4.89, 7.88, 10.86, 13.85, 16.84, 19.82, 22.81],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (
            On::Back(41.2),
            &[
                hole(Kind::Glazed, &[8.57], 0.45, [0.0, 2.1]),
                sash(&[2.67, 5.63, 11.53], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.2),
            &[
                sash(&[32.95, 36.25, 39.55], 0.46, [0.65, 2.75]),
                sash(&[36.25], 0.36, [3.95, 4.7]),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[32.95, 36.25, 39.55], 0.46, [0.65, 2.75]),
                sash(&[36.25], 0.36, [3.95, 4.7]),
            ],
        ),
        (
            On::Front(31.3),
            &[
                hole(Kind::Garage, &[3.18], 1.25, [-1.12, 1.03]),
                hole(Kind::Garage, &[7.11], 1.25, [-1.12, 1.03]),
                hole(Kind::Garage, &[11.04], 1.25, [-1.12, 1.03]),
            ],
        ),
        (On::Front(4.6), &[hole(Kind::Louvre, &[6.15, 7.05], 0.4, [4.9, 5.9])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.2, 12.48, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.11),
            posts: &[
                [0.3, 0.5],
                [3.27, 0.5],
                [4.35, 0.5],
                [6.45, 0.5],
                [9.21, 0.5],
                [12.18, 0.5],
                [0.3, 3.3],
                [12.18, 3.3],
            ],
            rails: &[
                &[[0.5, 0.5], [3.07, 0.5]],
                &[[3.47, 0.5], [4.15, 0.5]],
                &[[6.65, 0.5], [9.01, 0.5]],
                &[[9.41, 0.5], [11.98, 0.5]],
                &[[0.3, 0.7], [0.3, 3.1]],
                &[[12.18, 0.7], [12.18, 3.1]],
            ],
            steps: &[([5.4, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.77, 41.2, 9.38, 42.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.57, 42.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.4, -1.3], [5.4, -4.7]], 1.4)],
        coolers: &[[0.4, 33.9]],
        lot: &[
            [-1371.3, 1501.4],
            [-1421.8, 1500.7],
            [-1421.7, 1515.8],
            [-1371.0, 1516.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
