//! 874 Cherry St: a tall narrow house in beige boards with a front gable, dark red shutters and a porch on white columns, high above the street behind a brick wall and two flights of steps.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0337"],
    address: "874 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with its window in three parts, chimney, red shutters, porch, columns on brick piers, pickets, double door, steps with a white rail, low brick wall, clipped shrubs",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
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

crate::home_detail!(Vec2::new(-456.2, 176.2));

pub static HOME: Home = Home {
    at: [-451.71, 165.17, -179.8],
    floor: 11.81,
    coat: Coat {
        wall: C(0xd8c8aa),
        boards: Some(0.14),
        base: C(0x87493a),
        trim: C(0xf5f3ec),
        shutter: C(0x6a2420),
        roof: C(0x55595c),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.6, 4.45, 9.3, 19.8], 7.1, 0.35, Crown::Deep(11.2))],
    walls: &[
        (On::Front(4.45), &[hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(19.8),
            &[
                hole(Kind::Glazed, &[4.95], 0.45, [0.0, 2.1]),
                sash(&[2.05, 7.85], 0.46, [0.65, 2.75]),
                sash(&[2.05, 4.95, 7.85], 0.46, [4.3, 6.25]),
                sash(&[4.95], 0.36, [7.45, 8.55]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[5.99, 9.05, 12.12, 15.2, 18.27], 0.46, [0.65, 2.75]),
                sash(&[5.99, 9.05, 12.12, 15.2, 18.27], 0.46, [4.3, 6.25]),
            ],
        ),
        (
            On::Right(9.3),
            &[
                sash(&[5.99, 9.05, 12.12, 15.2, 18.27], 0.46, [0.65, 2.75]),
                sash(&[5.99, 9.05, 12.12, 15.2, 18.27], 0.46, [4.3, 6.25]),
            ],
        ),
        (
            On::Front(4.45),
            &[
                sash(&[5.6], 0.46, [0.5, 2.5]).shutters(),
                hole(Kind::Entrance, &[7.9], 0.5, [0.0, 2.3]),
                sash(&[3.0, 6.9], 0.46, [4.2, 6.0]).shutters(),
                hole(Kind::Arched(2), &[4.95], 0.4, [8.2, 9.2]),
                sash(&[4.1, 5.8], 0.24, [8.2, 9.2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.6, 1.4, 9.3, 4.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Raised(0.12, 0.8),
            posts: &[
                [0.9, 1.7],
                [1.95, 1.7],
                [4.05, 1.7],
                [6.3, 1.7],
                [9.0, 1.7],
                [0.9, 4.35],
                [9.0, 4.35],
            ],
            rails: &[
                &[[1.1, 1.7], [1.75, 1.7]],
                &[[4.25, 1.7], [6.1, 1.7]],
                &[[6.5, 1.7], [8.8, 1.7]],
                &[[0.9, 1.9], [0.9, 4.15]],
                &[[9.0, 1.9], [9.0, 4.15]],
            ],
            steps: &[([3.0, 1.4], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.15, 19.8, 5.75, 20.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.95, 20.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.0, 11.0],
        half: [0.5, 0.4],
        top: 12.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, -0.1], [3.0, -3.5]], 1.4)],
        shrubs: &[
            ([4.6, 0.4], 0.6, 0.9, Mat::DarkLeaf),
            ([6.0, 0.4], 0.6, 0.9, Mat::DarkLeaf),
            ([7.6, 0.4], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-451.5, 172.0, 1.5, 13.4],
            [-452.5, 227.0, 6.5, 8.1],
            [-461.0, 222.5, 3.0, 5.6],
            [-461.0, 202.0, 2.0, 3.6],
            [-462.0, 195.5, 1.5, 3.6],
        ],
        lot: &[
            [-451.0, 162.1],
            [-463.9, 162.5],
            [-463.2, 228.7],
            [-451.0, 228.7],
            [-450.8, 208.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
