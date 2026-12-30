//! 1241 Adams St: a narrow house of 1900 with two storeys, cross gables and a low porch.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0052"],
    address: "1241 Adams St",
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

crate::home_detail!(Vec2::new(-1289.6, 1478.6));

pub static HOME: Home = Home {
    at: [-1282.08, 1483.21, -90.7],
    floor: 32.82,
    coat: Coat {
        wall: C(0xe8e4d6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7d858d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.9, 2.95, 9.0, 16.0], 6.4, 0.35, Crown::Hip(8.7)),
        Part::new([0.9, 16.0, 9.0, 20.0], 2.7, 0.35, Crown::Shed(On::Back(0.0), 3.7)),
        Part::new([-3.11, 28.1, 3.86, 34.87], 2.23, 0.35, Crown::Hip(3.22)),
        Part::new([0.86, 7.4, 4.6, 12.0], 6.4, 0.35, Crown::Wide(8.6)).on(6.2),
        Part::new([5.3, 7.4, 9.04, 12.0], 6.4, 0.35, Crown::Wide(8.6)).on(6.2),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.25, 4.95], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(16.0),
            &[sash(&[2.25, 4.95, 7.65], 0.46, [3.95, 5.7]).panes([2, 1])],
        ),
        (
            On::Left(0.9),
            &[
                sash(&[4.58, 7.84, 11.11, 14.37], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.58, 7.84, 11.11, 14.37], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.0),
            &[
                sash(&[4.58, 7.84, 11.11, 14.37], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.58, 7.84, 11.11, 14.37], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                hole(Kind::Glazed, &[4.95], 0.45, [0.0, 2.1]),
                sash(&[2.25, 7.65], 0.46, [0.65, 2.35]).panes([2, 1]),
            ],
        ),
        (On::Left(0.9), &[sash(&[18.0], 0.46, [0.65, 2.35]).panes([2, 1])]),
        (On::Right(9.0), &[sash(&[18.0], 0.46, [0.65, 2.35]).panes([2, 1])]),
        (
            On::Front(28.1),
            &[
                hole(Kind::Garage, &[-1.37], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[2.12], 1.25, [-0.65, 1.5]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.6, -0.3, 9.0, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Front(0.0), 3.8),
            post: Post::Square(0.12),
            posts: &[
                [0.9, 0.0],
                [3.5, 0.0],
                [4.15, 0.0],
                [6.25, 0.0],
                [8.7, 0.0],
                [0.9, 2.85],
                [8.7, 2.85],
            ],
            rails: &[
                &[[1.1, 0.0], [3.3, 0.0]],
                &[[6.45, 0.0], [8.5, 0.0]],
                &[[0.9, 0.2], [0.9, 2.65]],
                &[[8.7, 0.2], [8.7, 2.65]],
            ],
            steps: &[([5.2, -0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.15, 20.0, 5.75, 21.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.95, 21.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [7.8, 6.0],
        half: [0.5, 0.4],
        top: 9.9,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.2, -1.8], [5.2, -13.7]], 1.4)],
        coolers: &[[10.6, 11.8], [10.6, 9.8]],
        trees: &[
            [-1308.0, 1474.5, 5.5, 20.1],
            [-1284.5, 1472.5, 2.0, 22.0],
            [-1313.0, 1472.0, 6.5, 19.0],
            [-1280.5, 1479.5, 2.0, 19.5],
            [-1308.5, 1484.0, 3.0, 17.5],
            [-1294.0, 1471.0, 1.5, 5.0],
        ],
        lot: &[
            [-1275.2, 1471.0],
            [-1314.8, 1470.8],
            [-1314.2, 1486.4],
            [-1275.0, 1486.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
