//! 1620 Rembert Avenue: a tan house of 1890 with two storeys, a weathered metal roof, a gable with a round window, three brick chimneys and a porch on round white columns.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0414"],
    address: "1620 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim with a red band, gable with its round window, chimneys, porch, columns, rail with a red handrail, brick steps at the left, windows, lawn, shrubs, low white wall",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "White and rust-red metal roof, brown porch roof, brick walk, drive, shed",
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
    also: &[Vec2::new(-1393.2, 1368.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1397.7, 1349.1));

pub static HOME: Home = Home {
    at: [-1393.13, 1338.30, 179.1],
    floor: 30.56,
    coat: Coat {
        wall: C(0xc0ab8c),
        boards: Some(0.14),
        base: C(0x9a7a6c),
        trim: C(0xf4f2ec),
        shutter: C(0x2a302e),
        roof: C(0xc9c2b8),
        door: C(0x5a3426),
    },
    parts: &[
        Part::new([0.2, 3.4, 9.7, 17.0], 7.3, 0.35, Crown::Hip(11.6)),
        Part::new([0.0, 17.0, 7.4, 20.3], 6.2, 0.35, Crown::Shed(On::Front(0.0), 7.2)),
        Part::new([7.4, 17.0, 9.2, 20.3], 4.4, 0.12, Crown::Flat(0.0)),
        Part::new(
            [-2.55, 25.97, 2.4, 33.37],
            2.44,
            0.35,
            Crown::Shed(On::Front(0.0), 3.01),
        ),
        Part::new([2.4, 25.97, 3.78, 33.37], 5.49, 0.12, Crown::Flat(0.0)),
        Part::new([3.4, 3.3, 9.8, 9.0], 7.3, 0.4, Crown::Deep(10.8)).on(6.9),
    ],
    walls: &[
        (On::Front(3.4), &[hole(Kind::Glazed, &[2.2], 0.48, [0.0, 2.15])]),
        (On::Back(17.0), &[sash(&[8.55], 0.46, [4.4, 6.35]).panes([1, 1])]),
        (
            On::Left(0.2),
            &[
                sash(&[5.1, 8.5, 11.9, 15.3], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.1, 8.5, 11.9, 15.3], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.7),
            &[
                sash(&[5.1, 8.5, 11.9, 15.3], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.1, 8.5, 11.9, 15.3], 0.46, [4.4, 6.35]).panes([1, 1]),
            ],
        ),
        (
            On::Back(20.3),
            &[
                hole(Kind::Glazed, &[5.55], 0.45, [0.0, 2.1]),
                sash(&[1.85], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[1.85, 5.55], 0.46, [3.85, 5.6]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[18.65], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[18.65], 0.46, [3.85, 5.6]).panes([1, 1]),
            ],
        ),
        (On::Back(20.3), &[sash(&[8.3], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(9.2), &[sash(&[18.65], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(25.97), &[hole(Kind::Garage, &[-0.08], 1.25, [-0.75, 1.4])]),
        (
            On::Front(3.4),
            &[
                sash(&[5.0, 7.8], 0.46, [0.3, 2.5]),
                sash(&[2.2, 4.9, 7.6], 0.44, [4.4, 6.2]),
            ],
        ),
        (On::Front(3.3), &[hole(Kind::Arched(1), &[6.6], 0.28, [8.9, 8.95])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.0, 9.8, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.12),
            posts: &[[0.7, 0.3], [3.63, 0.3], [6.57, 0.3], [9.5, 0.3], [0.7, 3.3], [9.5, 3.3]],
            rails: &[
                &[[3.83, 0.3], [6.37, 0.3]],
                &[[6.77, 0.3], [9.3, 0.3]],
                &[[0.7, 0.5], [0.7, 3.1]],
                &[[9.5, 0.5], [9.5, 3.1]],
            ],
            steps: &[([2.2, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.75, 20.3, 6.35, 21.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.55, 21.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.9, 5.4],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0xa4543c),
        },
        Stack {
            at: [8.8, 10.0],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0xa4543c),
        },
        Stack {
            at: [4.8, 17.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0xa4543c),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[2.2, -1.5], [2.2, -5.65]], 1.4)],
        shrubs: &[
            ([4.4, -1.2], 0.5, 0.8, Mat::DarkLeaf),
            ([5.8, -1.2], 0.5, 0.8, Mat::DarkLeaf),
            ([7.2, -1.2], 0.5, 0.8, Mat::DarkLeaf),
            ([8.6, -1.2], 0.5, 0.8, Mat::DarkLeaf),
        ],
        coolers: &[[10.1, 22.8]],
        trees: &[[-1405.5, 1344.5, 3.0, 8.4], [-1398.5, 1368.0, 2.0, 5.9]],
        lot: &[
            [-1390.9, 1332.3],
            [-1405.5, 1332.5],
            [-1406.0, 1371.6],
            [-1390.8, 1371.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
