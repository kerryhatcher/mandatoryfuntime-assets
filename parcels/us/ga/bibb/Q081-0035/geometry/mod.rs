//! 975 Park Place: a pale yellow house on a raised base with a porch across its front on tall round white columns under a flat white roof, behind a great tree.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0035"],
    address: "975 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, columns, rail, brick steps with iron rails, tall window, lawn, tree, narrow drive, bird bath",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "White porch roof, grey roof with chimneys, back porch",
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

crate::home_detail!(Vec2::new(-612.8, 1104.2));

pub static HOME: Home = Home {
    at: [-600.34, 1108.67, -102.6],
    floor: 38.10,
    coat: Coat {
        wall: C(0xf0e4b4),
        boards: Some(0.14),
        base: C(0xe6dcb4),
        trim: C(0xf7f5ee),
        shutter: C(0x2a302e),
        roof: C(0x7f8386),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 3.2, 12.7, 21.3], 4.2, 0.35, Crown::Hip(7.8)),
        Part::new([8.1, 21.3, 14.6, 28.0], 2.9, 0.35, Crown::Deep(4.2)),
        Part::new([3.9, 21.3, 8.1, 23.8], 2.5, 0.35, Crown::Shed(On::Front(0.0), 3.1)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15]),
                sash(&[2.02, 5.07, 8.12, 11.17], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (On::Back(21.3), &[sash(&[2.1], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Left(0.5),
            &[sash(&[4.71, 7.73, 10.74, 13.76, 16.78, 19.79], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(12.7),
            &[sash(&[4.71, 7.73, 10.74, 13.76, 16.78, 19.79], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Front(21.3), &[sash(&[13.65], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Back(28.0),
            &[
                hole(Kind::Glazed, &[12.97], 0.45, [0.0, 2.1]),
                sash(&[9.72], 0.46, [0.65, 2.55]).panes([2, 2]),
            ],
        ),
        (On::Left(8.1), &[sash(&[25.85], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Right(14.6),
            &[sash(&[22.98, 26.32], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (On::Back(23.8), &[sash(&[6.0], 0.42, [0.65, 2.15]).panes([2, 2])]),
        (On::Left(3.9), &[sash(&[22.55], 0.42, [0.65, 2.15]).panes([2, 2])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 12.7, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [0.3, 0.3],
                [3.32, 0.3],
                [5.35, 0.3],
                [7.45, 0.3],
                [9.38, 0.3],
                [12.4, 0.3],
                [0.3, 3.1],
                [12.4, 3.1],
            ],
            rails: &[
                &[[0.5, 0.3], [3.12, 0.3]],
                &[[3.52, 0.3], [5.15, 0.3]],
                &[[7.65, 0.3], [9.18, 0.3]],
                &[[9.57, 0.3], [12.2, 0.3]],
                &[[0.3, 0.5], [0.3, 2.9]],
                &[[12.4, 0.5], [12.4, 2.9]],
            ],
            steps: &[([6.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.17, 28.0, 13.78, 29.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.97, 29.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.4, 8.0],
            half: [0.5, 0.4],
            top: 9.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.2, 13.2],
            half: [0.5, 0.4],
            top: 8.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.4, -1.5], [6.4, -4.65]], 1.2)],
        shrubs: &[
            ([13.2, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([2.2, -2.2], 0.5, 1.12, Mat::DarkLeaf),
            ([14.3, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([3.3, -2.2], 0.5, 1.25, Mat::DarkLeaf),
            ([4.4, -1.1], 0.5, 1.41, Mat::DarkLeaf),
            ([1.1, -1.1], 0.5, 1.19, Mat::DarkLeaf),
            ([2.2, -1.1], 0.5, 1.13, Mat::DarkLeaf),
            ([3.3, -1.1], 0.5, 1.34, Mat::DarkLeaf),
        ],
        trees: &[
            [-643.5, 1106.0, 6.0, 22.5],
            [-652.5, 1112.0, 5.0, 21.8],
            [-639.0, 1110.0, 7.0, 22.1],
            [-628.5, 1111.0, 2.5, 22.4],
            [-634.5, 1120.0, 7.0, 21.2],
            [-657.0, 1112.0, 3.0, 20.7],
            [-647.0, 1113.5, 6.0, 19.8],
            [-657.0, 1121.0, 2.5, 20.2],
            [-661.5, 1119.0, 6.0, 17.9],
            [-645.5, 1119.5, 7.0, 15.8],
            [-597.5, 1112.0, 2.5, 14.8],
            [-633.5, 1106.5, 2.0, 13.6],
            [-643.0, 1126.0, 7.0, 11.4],
        ],
        lot: &[[-601.2, 1093.7], [-663.2, 1111.4], [-659.0, 1131.2], [-596.6, 1113.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
