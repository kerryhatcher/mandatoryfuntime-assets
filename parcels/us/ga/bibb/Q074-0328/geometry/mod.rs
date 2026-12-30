//! 471 Spring St: a house of about 1900 with a dark roof in many gables, three chimneys and a porch round its corner under a flat roof with a white edge.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0328"],
    address: "471 Spring St",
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

crate::home_detail!(Vec2::new(-531.8, 263.6));

pub static HOME: Home = Home {
    at: [-521.77, 270.56, -97.8],
    floor: 20.37,
    coat: Coat {
        wall: C(0xe7e2d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf4f2ec),
        shutter: C(0x2a302e),
        roof: C(0x54565a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.4, 2.4, 12.3, 13.2], 6.6, 0.35, Crown::Hip(9.6)),
        Part::new([4.8, 13.2, 12.6, 19.2], 5.8, 0.35, Crown::Deep(8.6)),
        Part::new([12.3, 7.6, 14.7, 13.2], 6.5, 0.35, Crown::Hip(7.9)),
        Part::new([11.18, 28.7, 15.45, 33.89], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([7.4, 2.34, 12.34, 9.0], 6.6, 0.35, Crown::Deep(9.4)).on(6.2),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[7.35, 10.65], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(13.2),
            &[
                sash(&[3.5], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.5], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Left(2.4),
            &[
                sash(&[4.2, 7.8, 11.4], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[9.3, 11.9], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.3),
            &[
                sash(&[3.65, 6.15], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.65, 6.15], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Back(19.2),
            &[
                hole(Kind::Glazed, &[8.7], 0.45, [0.0, 2.1]),
                sash(&[6.1, 11.3], 0.46, [0.65, 2.5]).panes([2, 1]),
                sash(&[6.1, 8.7, 11.3], 0.46, [3.65, 5.35]).panes([2, 1]),
                sash(&[8.7], 0.36, [6.15, 7.25]).panes([2, 1]),
            ],
        ),
        (
            On::Left(4.8),
            &[
                sash(&[14.7, 17.7], 0.46, [0.65, 2.5]).panes([2, 1]),
                sash(&[14.7, 17.7], 0.46, [3.65, 5.35]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.6),
            &[
                sash(&[14.7, 17.7], 0.46, [0.65, 2.5]).panes([2, 1]),
                sash(&[14.7, 17.7], 0.46, [3.65, 5.35]).panes([2, 1]),
            ],
        ),
        (
            On::Front(7.6),
            &[
                sash(&[13.5], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[13.5], 0.46, [4.0, 5.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(13.2),
            &[
                sash(&[13.6], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[13.6], 0.46, [4.0, 5.75]).panes([2, 1]),
            ],
        ),
        (
            On::Right(14.7),
            &[
                sash(&[9.0, 11.8], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[9.0, 11.8], 0.46, [4.0, 5.75]).panes([2, 1]),
            ],
        ),
        (On::Front(28.7), &[hole(Kind::Garage, &[13.31], 1.25, [-1.1, 1.05])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.3, 12.3, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.3, 0.0],
                [3.22, 0.0],
                [6.15, 0.0],
                [9.07, 0.0],
                [12.0, 0.0],
                [0.3, 2.3],
                [12.0, 2.3],
            ],
            rails: &[
                &[[0.5, 0.0], [3.02, 0.0]],
                &[[6.35, 0.0], [8.88, 0.0]],
                &[[9.27, 0.0], [11.8, 0.0]],
                &[[0.3, 0.2], [0.3, 2.1]],
                &[[12.0, 0.2], [12.0, 2.1]],
            ],
            steps: &[([5.0, -0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 2.4, 2.4, 8.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[[0.3, 2.7], [0.3, 5.3], [0.3, 7.9], [2.1, 7.7]],
            rails: &[
                &[[0.3, 2.9], [0.3, 5.1]],
                &[[0.3, 5.5], [0.3, 7.7]],
                &[[0.5, 7.7], [1.9, 7.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.9, 19.2, 9.5, 20.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.7, 20.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -1.8], [5.0, -8.62]], 1.4)],
        shrubs: &[
            ([3.3, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([8.8, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([9.9, -3.3], 0.5, 1.53, Mat::DarkLeaf),
            ([9.9, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([7.7, -1.1], 0.5, 1.14, Mat::DarkLeaf),
            ([3.3, -3.3], 0.5, 1.5, Mat::DarkLeaf),
            ([6.6, -2.2], 0.5, 1.45, Mat::DarkLeaf),
            ([0.0, -2.2], 0.5, 1.05, Mat::DarkLeaf),
            ([1.1, -1.1], 0.5, 0.75, Mat::DarkLeaf),
        ],
        trees: &[
            [-545.0, 274.5, 5.0, 11.5],
            [-517.0, 267.5, 3.5, 8.6],
            [-551.0, 258.5, 2.0, 3.7],
            [-546.0, 257.5, 2.5, 3.4],
            [-533.0, 273.5, 1.0, 3.7],
        ],
        lot: &[
            [-544.1, 257.0],
            [-556.2, 258.7],
            [-553.3, 276.9],
            [-515.1, 271.7],
            [-515.2, 254.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
