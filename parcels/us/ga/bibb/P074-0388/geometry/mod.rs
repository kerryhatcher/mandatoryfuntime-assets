//! 1133 Adams St: a house of about 1892 in pale yellow-green boards under a very steep roof with a flat top, with a white frame like a pergola on the brick piers of its porch.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0388"],
    address: "1133 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, roof, porch frame on brick piers and shrubs",
            known: Known::Seen,
            from: "Background of photos of 1119, looked at only",
        },
        Evidence {
            what: "The door, most windows and the back",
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

crate::home_detail!(Vec2::new(-1293.1, 1316.3));

pub static HOME: Home = Home {
    at: [-1282.04, 1323.06, -90.6],
    floor: 30.42,
    coat: Coat {
        wall: C(0xe3e4c2),
        boards: Some(0.14),
        base: C(0x8e4c3b),
        trim: C(0xf4f1e4),
        shutter: C(0x2a302e),
        roof: C(0x4a5a6c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [0.3, 3.0, 12.9, 21.2],
            4.2,
            0.35,
            Crown::Deck([3.4, 6.2, 9.8, 18.0], 8.0),
        ),
        Part::new([0.3, 1.3, 5.3, 3.0], 3.6, 0.35, Crown::Shed(On::Front(0.0), 4.2)),
        Part::new([0.3, 21.2, 7.6, 25.3], 2.9, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[7.2, 11.0], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(21.2), &[sash(&[8.85, 11.55], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.3),
            &[sash(&[4.52, 7.55, 10.58, 13.62, 16.65, 19.68], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(12.9),
            &[sash(&[4.52, 7.55, 10.58, 13.62, 16.65, 19.68], 0.46, [0.65, 2.75])],
        ),
        (On::Front(1.3), &[sash(&[1.55, 4.05], 0.46, [0.65, 2.75])]),
        (On::Left(0.3), &[sash(&[2.15], 0.46, [0.65, 2.75])]),
        (On::Right(5.3), &[sash(&[2.15], 0.46, [0.65, 2.75])]),
        (
            On::Back(25.3),
            &[
                hole(Kind::Glazed, &[5.77], 0.45, [0.0, 2.1]),
                sash(&[2.12], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.3), &[sash(&[23.25], 0.46, [0.65, 2.55])]),
        (On::Right(7.6), &[sash(&[23.25], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [5.3, -0.2, 13.4, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.13, 1.1),
            posts: &[
                [5.6, 0.1],
                [8.1, 0.1],
                [10.35, 0.1],
                [12.45, 0.1],
                [13.1, 0.1],
                [13.1, 2.9],
            ],
            rails: &[
                &[[5.8, 0.1], [7.9, 0.1]],
                &[[8.3, 0.1], [10.15, 0.1]],
                &[[13.1, 0.3], [13.1, 2.7]],
            ],
            steps: &[([11.4, -0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.97, 25.3, 6.57, 26.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.77, 26.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.0, 6.4],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.3, 8.8],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.0, 13.0],
            half: [0.5, 0.4],
            top: 8.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[
            (
                Mat::Concrete,
                &[[11.4, -1.7], [11.8, -3.2], [10.6, -5.0], [7.6, -6.4], [7.4, -11.0]],
                1.8,
            ),
            (Mat::Concrete, &[[13.6, -1.6], [13.7, 20.0]], 0.9),
        ],
        trees: &[
            [-1309.0, 1324.0, 4.5, 20.9],
            [-1314.0, 1324.5, 7.0, 19.5],
            [-1311.5, 1317.0, 3.0, 18.0],
            [-1325.0, 1310.5, 5.5, 13.0],
            [-1309.5, 1310.5, 5.0, 7.3],
            [-1290.5, 1324.5, 1.5, 8.7],
        ],
        lot: &[
            [-1317.9, 1309.0],
            [-1326.9, 1309.1],
            [-1326.6, 1325.0],
            [-1278.0, 1325.5],
            [-1278.1, 1309.8],
            [-1314.4, 1309.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
