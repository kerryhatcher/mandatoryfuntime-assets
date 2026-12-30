//! 853 Cherry St: a dark brick house of flats, alike on both sides, with two square towers that each have a porch on both floors, wide brick arches above and an arched entry between them.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0216"],
    address: "853 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, towers, porches with their arches, picket rails and solid parapets, entry with its green door, steps between brick piers, lamp post, post boxes on a post, low wall along the drive",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Hipped roof, chimneys, lawns, walk",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides and the back",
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

crate::home_detail!(Vec2::new(-425.7, 117.9));

pub static HOME: Home = Home {
    at: [-434.72, 133.75, 0.5],
    floor: 9.15,
    coat: Coat {
        wall: C(0x5e362d),
        boards: None,
        base: C(0x54302a),
        trim: C(0xe8dfc8),
        shutter: C(0x2a302e),
        roof: C(0x4b4e50),
        door: C(0x1f3a2a),
    },
    parts: &[
        Part::new([0.9, 3.0, 15.4, 29.7], 6.7, 0.35, Crown::Hip(8.2)),
        Part::new([0.55, 0.0, 7.15, 3.1], 7.3, 0.04, Crown::Flat(0.0)).on(5.7),
        Part::new([9.25, 0.0, 15.65, 3.1], 7.3, 0.04, Crown::Flat(0.0)).on(5.7),
    ],
    lumps: &[
        ([1.0, 0.15, 6.7, 0.42], -0.4, 0.95, C(0x5e362d)),
        ([9.7, 0.15, 15.2, 0.42], -0.4, 0.95, C(0x5e362d)),
    ],
    walls: &[
        (On::Front(3.0), &[hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(29.7),
            &[
                hole(Kind::Glazed, &[8.15], 0.45, [0.0, 2.1]),
                sash(&[2.35, 5.25, 11.05, 13.95], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[2.35, 5.25, 8.15, 11.05, 13.95], 0.46, [4.1, 5.85]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.9),
            &[
                sash(
                    &[4.48, 7.45, 10.42, 13.38, 16.35, 19.32, 22.28, 25.25, 28.22],
                    0.46,
                    [0.65, 2.55],
                )
                .panes([3, 1]),
                sash(
                    &[4.48, 7.45, 10.42, 13.38, 16.35, 19.32, 22.28, 25.25, 28.22],
                    0.46,
                    [4.1, 5.85],
                )
                .panes([3, 1]),
            ],
        ),
        (
            On::Right(15.4),
            &[
                sash(
                    &[4.48, 7.45, 10.42, 13.38, 16.35, 19.32, 22.28, 25.25, 28.22],
                    0.46,
                    [0.65, 2.55],
                )
                .panes([3, 1]),
                sash(
                    &[4.48, 7.45, 10.42, 13.38, 16.35, 19.32, 22.28, 25.25, 28.22],
                    0.46,
                    [4.1, 5.85],
                )
                .panes([3, 1]),
            ],
        ),
        (
            On::Front(3.0),
            &[
                sash(&[2.6, 5.0, 11.4, 13.8], 0.5, [0.4, 2.4]).panes([3, 1]),
                sash(&[2.6, 5.0, 7.7, 8.7, 11.4, 13.8], 0.42, [3.9, 5.6]).panes([3, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [7.4, 1.9, 9.0, 3.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.2, 1.9], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.35, 29.7, 8.95, 30.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.15, 30.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.55, 0.0, 7.15, 3.0],
            y: [-0.06, 2.7],
            beam: 0.5,
            over: 0.02,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.32),
            posts: &[[0.95, 0.4], [6.75, 0.4]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.55, 0.0, 7.15, 3.0],
            y: [3.3, 5.3],
            beam: 0.45,
            over: 0.02,
            roof: Crown::Bare,
            post: Post::Brick(0.32),
            posts: &[[0.95, 0.4], [6.75, 0.4]],
            rails: &[
                &[[1.35, 0.4], [6.35, 0.4]],
                &[[0.95, 0.8], [0.95, 2.9]],
                &[[6.75, 0.8], [6.75, 2.9]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.25, 0.0, 15.65, 3.0],
            y: [-0.06, 2.7],
            beam: 0.5,
            over: 0.02,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.32),
            posts: &[[9.65, 0.4], [15.25, 0.4]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.25, 0.0, 15.65, 3.0],
            y: [3.3, 5.3],
            beam: 0.45,
            over: 0.02,
            roof: Crown::Bare,
            post: Post::Brick(0.32),
            posts: &[[9.65, 0.4], [15.25, 0.4]],
            rails: &[
                &[[10.05, 0.4], [14.85, 0.4]],
                &[[9.65, 0.8], [9.65, 2.9]],
                &[[15.25, 0.8], [15.25, 2.9]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.0, 16.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x5e362d),
        },
        Stack {
            at: [14.2, 16.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x5e362d),
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[16.3, -6.0], [19.0, -6.0], [19.0, 26.0], [16.3, 26.0]])],
        paths: &[(Mat::Concrete, &[[8.2, 1.5], [8.2, -1.9]], 2.2)],
        shrubs: &[
            ([1.6, -0.8], 0.5, 0.7, Mat::DarkLeaf),
            ([5.6, -0.8], 0.5, 0.7, Mat::DarkLeaf),
            ([10.4, -0.8], 0.5, 0.7, Mat::DarkLeaf),
            ([14.4, -0.8], 0.5, 0.7, Mat::DarkLeaf),
        ],
        lot: &[[-417.1, 99.5], [-435.7, 99.3], [-435.2, 131.4], [-416.9, 131.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
