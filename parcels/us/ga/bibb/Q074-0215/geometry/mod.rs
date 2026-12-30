//! 859 Cherry St: a house of about 1900 in pale blue-grey boards with a steep front gable, a wide window in it and a low hipped porch on five white columns.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0215"],
    address: "859 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with its attic window, windows, porch, columns, pickets, door with panes above, walk of bricks, round shrubs, drive",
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

crate::home_detail!(Vec2::new(-442.4, 121.9));

pub static HOME: Home = Home {
    at: [-449.76, 131.05, 1.4],
    floor: 8.74,
    coat: Coat {
        wall: C(0xa9b9c4),
        boards: Some(0.14),
        base: C(0x8c8f90),
        trim: C(0xf5f5f1),
        shutter: C(0x2a302e),
        roof: C(0x6e7276),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.96, 3.4, 11.1, 20.6], 7.2, 0.35, Crown::Deep(10.7)),
        Part::new([11.1, 5.0, 12.5, 14.7], 6.8, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(3.4), &[hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.6),
            &[
                hole(Kind::Glazed, &[6.53], 0.45, [0.0, 2.1]),
                sash(&[3.48, 9.58], 0.46, [0.65, 2.75]),
                sash(&[3.48, 6.53, 9.58], 0.46, [4.35, 6.3]),
                sash(&[6.53], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Left(1.96),
            &[
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [0.65, 2.75]),
                sash(&[4.83, 7.7, 10.57, 13.43, 16.3, 19.17], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Right(11.1),
            &[
                sash(&[4.1, 16.1, 19.1], 0.46, [0.65, 2.75]),
                sash(&[4.1, 16.1, 19.1], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Front(5.0),
            &[sash(&[11.8], 0.46, [0.65, 2.55]), sash(&[11.8], 0.46, [4.15, 5.9])],
        ),
        (
            On::Back(14.7),
            &[sash(&[11.8], 0.46, [0.65, 2.55]), sash(&[11.8], 0.46, [4.15, 5.9])],
        ),
        (
            On::Right(12.5),
            &[
                sash(&[6.62, 9.85, 13.08], 0.46, [0.65, 2.55]),
                sash(&[6.62, 9.85, 13.08], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Front(3.4),
            &[
                sash(&[3.8, 4.8], 0.45, [0.4, 2.4]),
                sash(&[3.9, 4.9, 8.6], 0.45, [4.1, 5.9]),
                sash(&[5.7, 6.5, 7.3], 0.34, [7.9, 9.1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.9, 0.0, 11.2, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [2.2, 0.3],
                [5.1, 0.3],
                [6.35, 0.3],
                [8.45, 0.3],
                [10.9, 0.3],
                [2.2, 3.3],
                [10.9, 3.3],
            ],
            rails: &[
                &[[2.4, 0.3], [4.9, 0.3]],
                &[[5.3, 0.3], [6.15, 0.3]],
                &[[8.65, 0.3], [10.7, 0.3]],
                &[[2.2, 0.5], [2.2, 3.1]],
                &[[10.9, 0.5], [10.9, 3.1]],
            ],
            steps: &[([7.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.73, 20.6, 7.33, 21.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.53, 21.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[12.9, -7.0], [15.4, -7.0], [15.4, 16.0], [12.9, 16.0]])],
        paths: &[(Mat::Concrete, &[[7.4, -1.5], [7.4, -4.9]], 1.4)],
        shrubs: &[
            ([2.8, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([4.2, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([5.6, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([9.4, -0.8], 0.6, 0.8, Mat::DarkLeaf),
            ([10.6, -0.8], 0.6, 0.8, Mat::DarkLeaf),
        ],
        trees: &[[-440.0, 103.0, 5.5, 9.2]],
        lot: &[[-435.7, 99.3], [-449.8, 99.1], [-449.1, 131.1], [-435.2, 131.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
