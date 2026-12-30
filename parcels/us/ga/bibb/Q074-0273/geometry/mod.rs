//! 957 Magnolia St: a broad low house with a roof in hips and gables round a flat top, four brick chimneys and a long porch with steps in its middle.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0273"],
    address: "957 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roof with its flat top, chimneys, white posts of the porch, steps, round shrubs, sheds",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-611.8, 214.2));

pub static HOME: Home = Home {
    at: [-614.20, 226.47, -31.0],
    floor: 16.28,
    coat: Coat {
        wall: C(0xe8e4d8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0x5d6064),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [1.8, 3.4, 15.1, 19.4],
            3.9,
            0.35,
            Crown::Deck([5.6, 8.6, 11.0, 13.0], 6.7),
        ),
        Part::new([15.1, 2.4, 17.3, 6.1], 3.8, 0.35, Crown::Hip(4.8)),
        Part::new([0.0, 2.4, 1.8, 5.9], 3.8, 0.35, Crown::Hip(4.6)),
        Part::new([-3.16, 25.21, 2.84, 28.28], 4.4, 0.12, Crown::Flat(0.0)),
        Part::new([9.8, 25.5, 15.76, 28.53], 3.9, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[3.46, 6.79, 10.11, 13.44], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(19.4),
            &[
                hole(Kind::Glazed, &[10.11], 0.45, [0.0, 2.1]),
                sash(&[3.46, 6.79, 13.44], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.8),
            &[sash(&[7.5, 10.9, 14.3, 17.7], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(15.1),
            &[sash(&[7.68, 11.03, 14.38, 17.73], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Front(2.4), &[sash(&[16.2], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Back(6.1), &[sash(&[16.2], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(17.3), &[sash(&[4.25], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Front(2.4), &[sash(&[0.9], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Back(5.9), &[sash(&[0.9], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Left(0.0), &[sash(&[4.15], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Front(25.21), &[hole(Kind::Garage, &[-0.16], 1.25, [-1.92, 0.23])]),
        (On::Front(25.5), &[hole(Kind::Garage, &[12.78], 1.25, [-1.92, 0.23])]),
    ],
    porches: &[
        Porch {
            deck: [1.8, 0.4, 15.1, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Doric(0.15),
            posts: &[
                [2.1, 0.7],
                [4.64, 0.7],
                [7.18, 0.7],
                [9.72, 0.7],
                [12.26, 0.7],
                [14.8, 0.7],
                [2.1, 3.3],
                [14.8, 3.3],
            ],
            rails: &[
                &[[2.3, 0.7], [4.44, 0.7]],
                &[[4.84, 0.7], [6.98, 0.7]],
                &[[9.92, 0.7], [12.06, 0.7]],
                &[[12.46, 0.7], [14.6, 0.7]],
                &[[2.1, 0.9], [2.1, 3.1]],
                &[[14.8, 0.9], [14.8, 3.1]],
            ],
            steps: &[([8.4, 0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.31, 19.4, 10.91, 20.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.11, 20.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.4, 13.4],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.6, 13.4],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.4, 6.4],
            half: [0.5, 0.4],
            top: 7.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.6, 8.0],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.4, -1.1], [8.4, -8.75]], 1.4)],
        shrubs: &[
            ([2.6, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([4.6, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([12.4, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([14.4, -1.0], 0.6, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-616.5, 200.0, 2.5, 17.8],
            [-621.0, 200.0, 2.5, 17.1],
            [-614.5, 229.5, 3.0, 12.3],
            [-623.5, 203.0, 2.0, 13.3],
        ],
        lot: &[
            [-614.6, 195.0],
            [-630.2, 205.1],
            [-614.8, 229.7],
            [-597.6, 219.5],
            [-609.2, 201.1],
            [-611.9, 197.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
