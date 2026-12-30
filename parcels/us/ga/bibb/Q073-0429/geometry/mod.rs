//! 864 Tatnall St: a white cottage of 1900 with two blue doors on one porch, high on a white base.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0429"],
    address: "864 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, both doors, small windows, porch, posts, rails and steps",
            known: Known::Seen,
            from: "Photo on a rental page, looked at only",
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

crate::home_detail!(Vec2::new(-1095.6, 1017.4));

pub static HOME: Home = Home {
    at: [-1102.62, 1013.64, 79.3],
    floor: 26.16,
    coat: Coat {
        wall: C(0xf2f1ec),
        boards: Some(0.14),
        base: C(0xe8e6df),
        trim: C(0xf5f4f0),
        shutter: C(0x2a302e),
        roof: C(0x4b4e52),
        door: C(0x3b8fb8),
    },
    parts: &[
        Part::new([0.5, 1.7, 7.9, 10.6], 2.78, 0.02, Crown::Bare),
        Part::new([0.5, -0.6, 7.9, 10.6], 2.8, 0.35, Crown::Wide(4.9)).on(2.4),
    ],
    walls: &[
        (On::Front(1.7), &[hole(Kind::Glazed, &[2.7], 0.48, [0.0, 2.15])]),
        (
            On::Back(10.6),
            &[
                hole(Kind::Glazed, &[6.05], 0.45, [0.0, 2.1]),
                sash(&[2.35], 0.46, [0.65, 2.43]),
            ],
        ),
        (On::Left(0.5), &[sash(&[3.18, 6.15, 9.12], 0.46, [0.65, 2.43])]),
        (On::Right(7.9), &[sash(&[3.18, 6.15, 9.12], 0.46, [0.65, 2.43])]),
        (On::Left(0.5), &[sash(&[5.0], 0.36, [3.15, 3.96])]),
        (On::Right(7.9), &[sash(&[5.0], 0.36, [3.15, 3.96])]),
        (
            On::Front(1.7),
            &[
                sash(&[1.35, 7.1], 0.32, [0.95, 1.95]).panes([2, 2]),
                hole(Kind::Door, &[5.75], 0.45, [0.0, 2.1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, -0.6, 7.9, 1.7],
            y: [-0.06, 2.4],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.08),
            posts: &[
                [0.8, -0.3],
                [3.07, -0.3],
                [5.33, -0.3],
                [7.6, -0.3],
                [0.8, 1.6],
                [7.6, 1.6],
            ],
            rails: &[
                &[[1.0, -0.3], [2.87, -0.3]],
                &[[5.53, -0.3], [7.4, -0.3]],
                &[[0.8, -0.1], [0.8, 1.4]],
                &[[7.6, -0.1], [7.6, 1.4]],
            ],
            steps: &[([4.2, -0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.25, 10.6, 6.85, 11.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.05, 11.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        trees: &[[-1088.5, 1022.0, 2.0, 12.3], [-1098.0, 1022.0, 1.5, 4.3]],
        lot: &[
            [-1086.8, 1009.3],
            [-1103.2, 1012.4],
            [-1100.8, 1025.0],
            [-1084.2, 1022.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
