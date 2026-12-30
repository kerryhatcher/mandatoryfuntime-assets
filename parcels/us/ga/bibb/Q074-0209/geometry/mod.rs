//! 372 Spring St: a house of about 1900 with a steep dark roof round a flat white top, a small lawn with round shrubs and a low wing behind.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0209"],
    address: "372 Spring St",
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

crate::home_detail!(Vec2::new(-479.6, 93.0));

pub static HOME: Home = Home {
    at: [-490.49, 85.03, 91.3],
    floor: 13.47,
    coat: Coat {
        wall: C(0xe6e1d3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d4f54),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [3.9, 1.7, 12.3, 15.2],
            7.4,
            0.35,
            Crown::Deck([3.95, 4.0, 7.4, 9.8], 10.4),
        ),
        Part::new([0.0, 4.1, 3.9, 13.5], 7.36, 0.35, Crown::Hip(9.0)),
        Part::new([3.9, 15.2, 12.3, 21.8], 2.5, 0.35, Crown::Shed(On::Front(0.0), 4.8)),
    ],
    walls: &[
        (
            On::Front(1.7),
            &[
                hole(Kind::Glazed, &[6.0], 0.48, [0.0, 2.15]),
                sash(&[8.1, 10.9], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(3.9),
            &[
                sash(&[2.8, 14.35], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.8, 14.35], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.3),
            &[
                sash(&[3.39, 6.76, 10.14, 13.51], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.39, 6.76, 10.14, 13.51], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Front(4.1),
            &[
                sash(&[1.95], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[1.95], 0.46, [4.43, 6.38]).panes([2, 1]),
            ],
        ),
        (
            On::Back(13.5),
            &[
                sash(&[1.95], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[1.95], 0.46, [4.43, 6.38]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[5.67, 8.8, 11.93], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.67, 8.8, 11.93], 0.46, [4.43, 6.38]).panes([2, 1]),
            ],
        ),
        (
            On::Back(21.8),
            &[
                hole(Kind::Glazed, &[8.1], 0.45, [0.0, 2.1]),
                sash(&[5.3, 10.9], 0.42, [0.65, 2.15]).panes([2, 1]),
            ],
        ),
        (
            On::Left(3.9),
            &[sash(&[16.85, 20.15], 0.42, [0.65, 2.15]).panes([2, 1])],
        ),
        (
            On::Right(12.3),
            &[sash(&[16.85, 20.15], 0.42, [0.65, 2.15]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.8, -0.1, 12.3, 1.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.7),
            post: Post::Square(0.12),
            posts: &[
                [3.1, 0.2],
                [4.95, 0.2],
                [7.05, 0.2],
                [9.03, 0.2],
                [12.0, 0.2],
                [3.1, 1.6],
                [12.0, 1.6],
            ],
            rails: &[
                &[[3.3, 0.2], [4.75, 0.2]],
                &[[7.25, 0.2], [8.83, 0.2]],
                &[[9.23, 0.2], [11.8, 0.2]],
                &[[3.1, 0.4], [3.1, 1.4]],
                &[[12.0, 0.4], [12.0, 1.4]],
            ],
            steps: &[([6.0, -0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.3, 21.8, 8.9, 22.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.1, 22.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.0, -1.6], [6.0, -5.0]], 1.4)],
        shrubs: &[
            ([3.6, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([8.2, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([9.8, -0.9], 0.6, 0.9, Mat::DarkLeaf),
            ([11.4, -0.9], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-464.5, 87.0, 3.5, 18.2],
            [-448.5, 85.0, 5.0, 14.4],
            [-467.5, 91.5, 2.5, 13.1],
            [-430.5, 87.0, 6.0, 12.0],
            [-440.5, 85.5, 7.0, 11.3],
            [-490.0, 85.5, 2.5, 8.7],
            [-421.0, 85.0, 5.5, 6.1],
            [-476.0, 87.5, 1.5, 5.8],
            [-490.0, 99.0, 1.5, 4.2],
        ],
        lot: &[
            [-480.7, 83.8],
            [-491.5, 84.1],
            [-491.3, 99.1],
            [-463.2, 99.0],
            [-417.1, 99.5],
            [-417.3, 83.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
