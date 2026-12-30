//! 1223 Adams St: a house of 1920 in blue-grey boards with a screened porch, a railed deck on its roof and a small dormer, behind a low wall of dry-laid stone.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0586"],
    address: "1223 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, brick base, screened porch, deck and rail, dormer, steps, stone wall, walk and drive",
            known: Known::Seen,
            from: "Street View of September 2019, looked at only",
        },
        Evidence {
            what: "The door and the right half of the front, behind an oak, and the back",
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
    also: &[Vec2::new(-1320.3, 1459.2)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1290.7, 1463.0));

pub static HOME: Home = Home {
    at: [-1282.30, 1468.90, -90.3],
    floor: 32.81,
    coat: Coat {
        wall: C(0x7c8a98),
        boards: Some(0.14),
        base: C(0x8a5244),
        trim: C(0xe6e4da),
        shutter: C(0x2a302e),
        roof: C(0xa4a5a4),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.7, 2.45, 11.8, 14.4], 6.8, 0.35, Crown::Hip(9.2)),
        Part::new([4.8, 14.4, 11.6, 18.7], 3.7, 0.12, Crown::Flat(0.0)),
        Part::new([6.73, 35.56, 13.99, 42.78], 2.02, 0.12, Crown::Flat(0.0)),
        Part::new([5.0, 4.0, 7.6, 7.6], 8.6, 0.2, Crown::Hip(9.4)).on(7.2),
    ],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[8.6], 0.48, [0.0, 2.15]),
                sash(&[2.09, 4.86, 10.41], 0.46, [0.65, 2.55]).panes([3, 1]),
            ],
        ),
        (
            On::Back(14.4),
            &[
                sash(&[2.7], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[2.09, 4.86, 7.64, 10.41], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.7),
            &[
                sash(&[3.94, 6.93, 9.92, 12.91], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[3.94, 6.93, 9.92, 12.91], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Right(11.8),
            &[
                sash(&[3.94, 6.93, 9.92, 12.91], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[3.94, 6.93, 9.92, 12.91], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Back(18.7),
            &[
                hole(Kind::Glazed, &[9.9], 0.45, [0.0, 2.1]),
                sash(&[6.5], 0.46, [0.65, 2.75]).panes([3, 1]),
            ],
        ),
        (On::Left(4.8), &[sash(&[16.55], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (On::Right(11.6), &[sash(&[16.55], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (
            On::Front(35.56),
            &[
                hole(Kind::Garage, &[8.54], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[12.18], 1.25, [-0.65, 1.5]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, -0.3, 11.8, 2.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.8, 0.0],
                [3.47, 0.0],
                [6.15, 0.0],
                [7.55, 0.0],
                [9.65, 0.0],
                [11.5, 0.0],
                [0.8, 2.35],
                [11.5, 2.35],
            ],
            rails: &[
                &[[1.0, 0.0], [3.27, 0.0]],
                &[[3.68, 0.0], [5.95, 0.0]],
                &[[6.35, 0.0], [7.35, 0.0]],
                &[[9.85, 0.0], [11.3, 0.0]],
                &[[0.8, 0.2], [0.8, 2.15]],
                &[[11.5, 0.2], [11.5, 2.15]],
            ],
            crest: &[&[[0.65, 2.35], [0.65, -0.15], [11.65, -0.15], [11.65, 2.35]]],
            steps: &[([8.6, -0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.1, 18.7, 10.7, 19.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.9, 19.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(
            Mat::Concrete,
            &[[12.8, -11.0], [15.2, -11.0], [15.2, 16.0], [12.8, 16.0]],
        )],
        paths: &[(Mat::Concrete, &[[8.6, -1.8], [8.6, -13.7]], 1.4)],
        trees: &[
            [-1280.5, 1469.0, 3.0, 22.5],
            [-1320.5, 1466.0, 3.5, 21.2],
            [-1278.0, 1464.5, 2.5, 20.5],
            [-1301.5, 1454.5, 3.0, 18.4],
            [-1300.0, 1465.5, 1.5, 19.2],
            [-1307.0, 1454.0, 2.5, 15.8],
            [-1300.0, 1468.5, 2.5, 13.8],
            [-1277.1, 1456.5, 2.0, 14.2],
            [-1316.5, 1453.0, 3.0, 7.2],
            [-1317.0, 1458.5, 1.5, 8.5],
        ],
        lot: &[
            [-1275.4, 1452.7],
            [-1323.0, 1453.0],
            [-1322.8, 1470.7],
            [-1275.2, 1471.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
