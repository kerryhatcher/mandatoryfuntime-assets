//! 1186 Appleton Avenue: a brown house with a red-brown hipped roof, a porch on square brick piers, a skirt of shingles above it and a second porch with a white rail over that.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0504"],
    address: "1186 Appleton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, cream trim, dormer, porch, piers, rails, shingled skirt with rafter ends, windows with dark shutters, door, lanterns, steps with planters, salmon-orange wall, palm",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Roof, white rail of a deck behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Its age: the county says 1950, the look is of about 1910",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-875.1, 1041.5));

pub static HOME: Home = Home {
    at: [-867.13, 1036.72, -153.0],
    floor: 37.18,
    coat: Coat {
        wall: C(0x7d5f48),
        boards: Some(0.14),
        base: C(0x8a4334),
        trim: C(0xf0ebdc),
        shutter: C(0x2a2624),
        roof: C(0x7a5145),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 2.7, 10.9, 13.7], 6.6, 0.35, Crown::Hip(9.8)),
        Part::new([0.4, 13.7, 7.3, 18.8], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([4.4, 4.0, 6.9, 7.4], 8.9, 0.25, Crown::Hip(9.6)).on(6.9),
    ],
    walls: &[
        (On::Front(2.7), &[hole(Kind::Glazed, &[3.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.7),
            &[
                sash(&[9.05], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[2.15, 5.65, 9.15], 0.46, [4.05, 5.8]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[4.08, 6.83, 9.57, 12.32], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.08, 6.83, 9.57, 12.32], 0.46, [4.05, 5.8]).panes([1, 1]),
            ],
        ),
        (
            On::Right(10.9),
            &[
                sash(&[4.08, 6.83, 9.57, 12.32], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.08, 6.83, 9.57, 12.32], 0.46, [4.05, 5.8]).panes([1, 1]),
            ],
        ),
        (
            On::Back(18.8),
            &[
                hole(Kind::Glazed, &[5.58], 0.45, [0.0, 2.1]),
                sash(&[2.12], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.4),
            &[sash(&[14.97, 17.52], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(7.3),
            &[sash(&[14.97, 17.52], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Front(2.7),
            &[
                sash(&[6.4, 9.0], 0.5, [0.5, 2.5]).shutters(),
                sash(&[2.4, 5.6, 8.8], 0.46, [4.2, 6.0]).shutters(),
            ],
        ),
        (On::Front(4.0), &[sash(&[5.2, 6.1], 0.34, [7.9, 8.7])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, -0.4, 10.9, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.2, 0.9),
            posts: &[
                [0.9, -0.1],
                [2.55, -0.1],
                [4.65, -0.1],
                [5.75, -0.1],
                [8.17, -0.1],
                [10.6, -0.1],
                [0.9, 2.6],
                [10.6, 2.6],
            ],
            rails: &[
                &[[1.1, -0.1], [2.35, -0.1]],
                &[[4.85, -0.1], [5.55, -0.1]],
                &[[5.95, -0.1], [7.97, -0.1]],
                &[[8.37, -0.1], [10.4, -0.1]],
                &[[0.9, 0.1], [0.9, 2.4]],
                &[[10.6, 0.1], [10.6, 2.4]],
            ],
            steps: &[([3.6, -0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.78, 18.8, 6.38, 19.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.58, 19.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.8, 9.0],
        half: [0.5, 0.4],
        top: 11.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        shrubs: &[
            ([1.4, -1.2], 0.7, 1.0, Mat::DarkLeaf),
            ([6.0, -1.2], 0.7, 1.0, Mat::DarkLeaf),
            ([7.6, -1.2], 0.7, 1.0, Mat::DarkLeaf),
            ([9.2, -1.2], 0.7, 1.0, Mat::DarkLeaf),
        ],
        trees: &[[-888.0, 1058.5, 3.0, 8.5], [-886.5, 1050.5, 4.5, 6.5]],
        lot: &[[-880.4, 1063.5], [-865.4, 1034.8], [-877.2, 1028.8], [-891.6, 1057.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
