//! 619 Orange St: a blue-grey cottage of about 1900 on a painted brick base high over the street, with a gable at its right that has a round vent, two red chimneys, a long porch on slender columns and a long concrete stair up its lawn.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0306"],
    address: "619 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, brackets under the eaves, gable with its round vent, chimneys, porch, columns, rail, dark door, large window, brick steps, wall of blocks, stair with cheeks, two round shrubs, great tree behind",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "White porch roof, small building behind",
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

crate::home_detail!(Vec2::new(-750.9, 632.8));

pub static HOME: Home = Home {
    at: [-743.01, 637.12, -105.6],
    floor: 36.63,
    coat: Coat {
        wall: C(0x93a3b2),
        boards: Some(0.14),
        base: C(0x9b8f86),
        trim: C(0xf4f4ef),
        shutter: C(0x2a302e),
        roof: C(0x8f9193),
        door: C(0x4a3022),
    },
    parts: &[
        Part::new([0.4, 1.9, 13.4, 13.6], 3.4, 0.35, Crown::Hip(6.6)),
        Part::new([-3.47, 35.77, 3.27, 39.52], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([8.0, 1.8, 13.4, 8.0], 3.4, 0.4, Crown::Deep(6.2)).on(3.0),
    ],
    walls: &[
        (On::Front(1.9), &[hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.6),
            &[
                hole(Kind::Glazed, &[8.53], 0.45, [0.0, 2.1]),
                sash(&[2.02, 5.28, 11.78], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.4),
            &[sash(&[3.36, 6.29, 9.21, 12.14], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(13.4),
            &[sash(&[3.36, 6.29, 9.21, 12.14], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Front(35.77),
            &[
                hole(Kind::Garage, &[-1.79], 1.25, [-1.14, 1.01]),
                hole(Kind::Garage, &[1.58], 1.25, [-1.14, 1.01]),
            ],
        ),
        (
            On::Front(1.9),
            &[
                sash(&[2.2, 4.2], 0.45, [0.4, 2.5]).panes([2, 2]),
                sash(&[10.6], 0.9, [0.4, 2.5]).panes([4, 2]),
            ],
        ),
        (On::Front(1.8), &[hole(Kind::Arched(1), &[10.7], 0.34, [4.5, 4.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, -0.4, 13.2, 1.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[
                [0.5, -0.1],
                [2.98, -0.1],
                [5.35, -0.1],
                [7.45, -0.1],
                [10.42, -0.1],
                [12.9, -0.1],
                [0.5, 1.8],
                [12.9, 1.8],
            ],
            rails: &[
                &[[0.7, -0.1], [2.78, -0.1]],
                &[[3.18, -0.1], [5.15, -0.1]],
                &[[8.14, -0.1], [10.22, -0.1]],
                &[[10.62, -0.1], [12.7, -0.1]],
                &[[0.5, 0.1], [0.5, 1.6]],
                &[[12.9, 0.1], [12.9, 1.6]],
            ],
            steps: &[([6.4, -0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.73, 13.6, 9.33, 14.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.53, 14.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.0, 6.4],
            half: [0.5, 0.4],
            top: 7.8,
            ink: C(0xa8503a),
        },
        Stack {
            at: [12.6, 5.4],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0xa8503a),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.4, -1.9], [6.4, -12.8]], 1.4)],
        shrubs: &[
            ([4.2, -1.6], 0.75, 1.5, Mat::DarkLeaf),
            ([8.6, -1.6], 0.75, 1.5, Mat::DarkLeaf),
            ([1.8, -1.2], 0.5, 0.8, Mat::DarkLeaf),
            ([11.6, -1.2], 0.5, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-774.5, 644.5, 4.5, 23.3],
            [-763.5, 639.5, 4.5, 16.3],
            [-755.0, 643.0, 2.0, 14.3],
            [-749.5, 641.0, 1.5, 11.4],
            [-743.0, 640.5, 1.5, 3.8],
        ],
        lot: &[[-737.1, 618.2], [-785.0, 632.4], [-779.8, 651.7], [-731.3, 637.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
