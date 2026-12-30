//! 1006 Magnolia St: a house of 1890 in dark blue boards with white frames, a porch on white columns with a turned rail, brick steps and hedges on both sides of its walk, under a great tree.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0301"],
    address: "1006 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, porch, columns, rail, door, paired windows, gable at the left, steps, hedges, bench",
            known: Known::Seen,
            from: "Photo of the tour Lights on Macon, looked at only, and photos of 2025 in papers of the county's design review",
        },
        Evidence {
            what: "Two trees beside the house were to be felled in 2025; those that the lidar shows there may be gone",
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

crate::home_detail!(Vec2::new(-656.0, 304.9));

pub static HOME: Home = Home {
    at: [-653.43, 293.31, 148.3],
    floor: 17.57,
    coat: Coat {
        wall: C(0x2d4450),
        boards: Some(0.14),
        base: C(0x5e6468),
        trim: C(0xf5f4ef),
        shutter: C(0x2a302e),
        roof: C(0x8a8d8f),
        door: C(0xe9e9e4),
    },
    parts: &[
        Part::new([2.4, 2.6, 12.6, 11.0], 5.9, 0.35, Crown::Hip(7.6)),
        Part::new([0.7, 11.0, 9.0, 28.5], 3.6, 0.35, Crown::Hip(5.7)),
        Part::new([9.0, 11.0, 15.0, 15.5], 3.2, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([2.6, 2.5, 6.4, 7.0], 5.9, 0.3, Crown::Deep(7.7)).on(5.5),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15])]),
        (On::Back(11.0), &[sash(&[4.0, 7.2], 0.46, [3.7, 5.45])]),
        (
            On::Left(2.4),
            &[
                sash(&[4.0, 6.8, 9.6], 0.46, [0.65, 2.55]),
                sash(&[4.0, 6.8, 9.6], 0.46, [3.7, 5.45]),
            ],
        ),
        (
            On::Right(12.6),
            &[
                sash(&[4.0, 6.8, 9.6], 0.46, [0.65, 2.55]),
                sash(&[4.0, 6.8, 9.6], 0.46, [3.7, 5.45]),
            ],
        ),
        (On::Front(11.0), &[sash(&[1.5], 0.46, [0.65, 2.75])]),
        (
            On::Back(28.5),
            &[
                hole(Kind::Glazed, &[4.85], 0.45, [0.0, 2.1]),
                sash(&[2.08, 7.62], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.7),
            &[sash(&[12.46, 15.38, 18.29, 21.21, 24.12, 27.04], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(9.0),
            &[sash(&[17.04, 20.31, 23.59, 26.86], 0.46, [0.65, 2.75])],
        ),
        (On::Front(11.0), &[sash(&[13.8], 0.46, [0.65, 2.55])]),
        (On::Back(15.5), &[sash(&[10.5, 13.5], 0.46, [0.65, 2.55])]),
        (On::Right(15.0), &[sash(&[13.25], 0.46, [0.65, 2.55])]),
        (
            On::Front(2.6),
            &[
                sash(&[4.0, 5.1, 9.8, 10.9], 0.45, [0.4, 2.4]),
                sash(&[4.0, 5.1, 7.4, 9.8, 10.9], 0.42, [3.9, 5.5]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [1.6, 0.0, 13.4, 2.6],
        y: [-0.06, 2.65],
        beam: 0.35,
        over: 0.35,
        roof: Crown::Flat(0.0),
        post: Post::Doric(0.14),
        posts: &[
            [1.9, 0.3],
            [4.7, 0.3],
            [6.35, 0.3],
            [8.45, 0.3],
            [10.3, 0.3],
            [13.1, 0.3],
            [1.9, 2.5],
            [13.1, 2.5],
        ],
        rails: &[
            &[[2.1, 0.3], [4.5, 0.3]],
            &[[4.9, 0.3], [6.15, 0.3]],
            &[[8.65, 0.3], [10.1, 0.3]],
            &[[10.5, 0.3], [12.9, 0.3]],
            &[[1.9, 0.5], [1.9, 2.3]],
            &[[13.1, 0.5], [13.1, 2.3]],
        ],
        steps: &[([7.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.4, -1.5], [7.4, -12.4]], 1.8)],
        shrubs: &[
            ([2.2, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([3.5, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([4.8, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([10.0, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([11.3, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([12.6, -1.0], 0.7, 1.1, Mat::DarkLeaf),
        ],
        coolers: &[[-0.6, 12.6]],
        trees: &[
            [-659.0, 292.5, 6.1, 25.7],
            [-643.0, 335.5, 6.5, 23.6],
            [-645.0, 339.5, 5.5, 22.9],
            [-640.5, 339.5, 6.0, 22.0],
            [-670.0, 303.5, 3.0, 17.1],
            [-655.5, 323.0, 5.5, 14.3],
            [-664.5, 303.0, 2.0, 15.5],
            [-633.0, 326.0, 6.5, 11.3],
            [-663.5, 307.0, 2.5, 11.8],
            [-661.5, 319.0, 1.5, 14.1],
            [-633.5, 334.0, 7.0, 10.0],
        ],
        lot: &[[-656.2, 287.1], [-674.7, 298.7], [-646.2, 344.0], [-627.0, 334.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
