//! 983 Park Place: a tan house of about 1910 with a gable of round-cut grey shingles, a small balcony with a white rail and a porch with a frieze of spindles whose steps lie under their own little gable.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0034"],
    address: "983 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white and rust trim, shingled gable with its small window, balcony, porch, turned posts, frieze, teal door, shrubs, drive, stepped walk",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Brown roof, flat-roofed garage, drives",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-609.3, 1120.1));

pub static HOME: Home = Home {
    at: [-598.32, 1121.94, -104.3],
    floor: 37.95,
    coat: Coat {
        wall: C(0xb7a585),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf2efe5),
        shutter: C(0x2a302e),
        roof: C(0x77604f),
        door: C(0x2f6f70),
    },
    parts: &[
        Part::new([0.0, 2.2, 8.4, 14.2], 6.8, 0.35, Crown::Deep(10.4)).brackets(),
        Part::new([1.2, 14.2, 9.6, 20.0], 3.8, 0.35, Crown::Shed(On::Front(0.0), 5.4)),
        Part::new([1.2, 20.0, 5.7, 23.6], 2.6, 0.12, Crown::Flat(0.0)),
        Part::new([-1.23, 32.13, 4.66, 39.2], 1.16, 0.12, Crown::Flat(0.0)),
        Part::new([5.8, -0.35, 8.5, 2.1], 3.3, 0.25, Crown::Deep(4.5)).on(3.0),
    ],
    walls: &[
        (On::Front(2.2), &[hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15])]),
        (On::Back(14.2), &[sash(&[4.2], 0.36, [7.15, 8.25]).panes([2, 1])]),
        (
            On::Left(0.0),
            &[
                sash(&[3.7, 6.7, 9.7, 12.7], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.7, 6.7, 9.7, 12.7], 0.46, [4.15, 5.9]).panes([2, 1]),
            ],
        ),
        (
            On::Right(8.4),
            &[
                sash(&[3.7, 6.7, 9.7, 12.7], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.7, 6.7, 9.7, 12.7], 0.46, [4.15, 5.9]).panes([2, 1]),
            ],
        ),
        (On::Back(20.0), &[sash(&[7.6], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Left(1.2),
            &[sash(&[15.65, 18.55], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(9.6),
            &[sash(&[15.65, 18.55], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Back(23.6), &[hole(Kind::Glazed, &[3.45], 0.45, [0.0, 2.1])]),
        (On::Left(1.2), &[sash(&[21.8], 0.42, [0.65, 2.25]).panes([2, 1])]),
        (On::Right(5.7), &[sash(&[21.8], 0.42, [0.65, 2.25]).panes([2, 1])]),
        (
            On::Front(2.2),
            &[
                sash(&[1.8, 4.2], 0.46, [0.3, 2.4]).panes([2, 1]),
                sash(&[1.8, 3.4], 0.42, [4.2, 6.0]).panes([2, 1]),
                sash(&[6.4], 0.44, [4.3, 6.0]).panes([2, 1]),
                sash(&[4.2], 0.4, [7.9, 8.8]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.2, 8.4, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.09),
            posts: &[[0.3, 0.1], [2.9, 0.1], [5.5, 0.1], [8.1, 0.1], [0.3, 2.1], [8.1, 2.1]],
            rails: &[
                &[[0.5, 0.1], [2.7, 0.1]],
                &[[3.1, 0.1], [5.3, 0.1]],
                &[[0.3, 0.3], [0.3, 1.9]],
                &[[8.1, 0.3], [8.1, 1.9]],
            ],
            steps: &[([7.0, -0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.65, 23.6, 4.25, 24.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.45, 24.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.9, 8.4],
        half: [0.5, 0.4],
        top: 11.8,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.7], [7.0, -6.1]], 1.2)],
        shrubs: &[
            ([0.8, -1.2], 0.8, 1.1, Mat::DarkLeaf),
            ([2.2, -1.3], 0.8, 1.1, Mat::DarkLeaf),
            ([3.6, -1.2], 0.8, 1.1, Mat::DarkLeaf),
            ([4.8, -1.2], 0.7, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-629.5, 1133.5, 3.0, 18.5],
            [-626.0, 1123.0, 5.0, 18.0],
            [-640.5, 1131.0, 6.4, 12.6],
            [-627.0, 1129.5, 1.5, 17.5],
            [-610.0, 1128.0, 4.5, 5.6],
        ],
        lot: &[[-596.6, 1113.7], [-644.2, 1127.1], [-641.0, 1138.6], [-594.0, 1125.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
