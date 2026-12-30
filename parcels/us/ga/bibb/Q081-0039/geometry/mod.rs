//! 941 Park Place: a narrow house of 1880 in dark blue-grey boards, with a red diamond of slats in its gable, a red door and a porch with turned posts and sawn brackets.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0039"],
    address: "941 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, gable with its diamond, brick chimney, three tall windows, porch, posts, brackets, rail, red door, brick steps, brick walk, raised beds, magnolia",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Grey roof, white addition behind, drive",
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

crate::home_detail!(Vec2::new(-631.0, 1033.3));

pub static HOME: Home = Home {
    at: [-619.76, 1031.63, -121.8],
    floor: 39.47,
    coat: Coat {
        wall: C(0x5a6572),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf2f1ec),
        shutter: C(0x2a302e),
        roof: C(0x85898c),
        door: C(0xa3282a),
    },
    parts: &[
        Part::new([0.0, 2.4, 8.4, 12.9], 6.9, 0.35, Crown::Deep(10.0)).brackets(),
        Part::new([1.2, 12.9, 8.4, 17.1], 3.5, 0.35, Crown::Deep(5.4)),
        Part::new([1.2, 17.1, 8.4, 21.2], 2.6, 0.35, Crown::Shed(On::Left(0.0), 3.5)),
        Part::new([3.04, 27.42, 8.77, 32.94], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[1.8], 0.48, [0.0, 2.15])]),
        (
            On::Back(12.9),
            &[
                sash(&[1.4, 4.2, 7.0], 0.46, [4.2, 6.15]).panes([2, 2]),
                sash(&[4.2], 0.36, [7.25, 8.35]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.15, 7.65, 11.15], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.15, 7.65, 11.15], 0.46, [4.2, 6.15]).panes([2, 2]),
            ],
        ),
        (
            On::Right(8.4),
            &[
                sash(&[4.15, 7.65, 11.15], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.15, 7.65, 11.15], 0.46, [4.2, 6.15]).panes([2, 2]),
            ],
        ),
        (On::Back(17.1), &[sash(&[4.8], 0.36, [3.85, 4.54]).panes([2, 2])]),
        (On::Left(1.2), &[sash(&[15.0], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(8.4), &[sash(&[15.0], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(21.2),
            &[
                hole(Kind::Glazed, &[6.6], 0.45, [0.0, 2.1]),
                sash(&[3.0], 0.42, [0.65, 2.25]).panes([2, 2]),
            ],
        ),
        (On::Left(1.2), &[sash(&[19.15], 0.42, [0.65, 2.25]).panes([2, 2])]),
        (On::Right(8.4), &[sash(&[19.15], 0.42, [0.65, 2.25]).panes([2, 2])]),
        (On::Front(27.42), &[hole(Kind::Garage, &[5.9], 1.25, [-0.65, 1.5])]),
        (
            On::Front(2.4),
            &[
                sash(&[4.4, 6.8], 0.46, [0.2, 2.5]).panes([2, 2]),
                sash(&[1.7, 4.2, 6.7], 0.44, [4.3, 6.2]).panes([2, 2]),
                hole(Kind::Louvre, &[4.2], 0.34, [7.9, 8.6]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.0, 8.4, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.09),
            posts: &[[0.5, 0.3], [3.03, 0.3], [5.57, 0.3], [8.1, 0.3], [0.5, 2.3], [8.1, 2.3]],
            rails: &[
                &[[3.23, 0.3], [5.37, 0.3]],
                &[[5.77, 0.3], [7.9, 0.3]],
                &[[0.5, 0.5], [0.5, 2.1]],
                &[[8.1, 0.5], [8.1, 2.1]],
            ],
            steps: &[([1.8, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.8, 21.2, 7.4, 22.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.6, 22.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.1, 7.5],
        half: [0.5, 0.4],
        top: 12.0,
        ink: C(0xa4543c),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[1.8, -1.5], [1.8, -6.9]], 1.5)],
        trees: &[
            [-652.0, 1052.5, 7.0, 26.3],
            [-646.5, 1049.5, 3.0, 23.7],
            [-627.5, 1038.5, 3.0, 23.6],
            [-653.0, 1045.5, 5.1, 21.6],
            [-632.5, 1042.5, 3.5, 21.3],
            [-643.9, 1040.6, 3.0, 10.8],
        ],
        lot: &[
            [-617.8, 1021.2],
            [-620.5, 1016.4],
            [-662.8, 1048.2],
            [-655.4, 1057.0],
            [-614.3, 1036.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
