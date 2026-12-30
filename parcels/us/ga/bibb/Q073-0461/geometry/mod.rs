//! 895 Tatnall St: a corner house of 1920 with steep gables and a porch across its front.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0461"],
    address: "895 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-1120.2, 1061.3));

pub static HOME: Home = Home {
    at: [-1113.36, 1066.75, -97.2],
    floor: 27.56,
    coat: Coat {
        wall: C(0xe2ddcf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4c4f54),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([9.2, 0.3, 13.5, 8.6], 3.3, 0.35, Crown::Deep(6.0)),
        Part::new([1.8, 3.0, 9.2, 9.0], 3.3, 0.35, Crown::Wide(6.0)),
        Part::new([1.8, 9.0, 5.6, 13.6], 3.3, 0.35, Crown::Deep(5.8)),
        Part::new([5.6, 9.0, 9.4, 15.4], 2.8, 0.35, Crown::Shed(On::Back(0.0), 4.0)),
    ],
    walls: &[
        (
            On::Front(0.3),
            &[sash(&[11.35], 0.46, [0.65, 2.55]), sash(&[11.35], 0.36, [3.65, 4.75])],
        ),
        (
            On::Back(8.6),
            &[sash(&[11.35], 0.46, [0.65, 2.55]), sash(&[11.35], 0.36, [3.65, 4.75])],
        ),
        (On::Left(9.2), &[sash(&[1.6], 0.46, [0.65, 2.55])]),
        (On::Right(13.5), &[sash(&[1.68, 4.45, 7.22], 0.46, [0.65, 2.55])]),
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[6.5], 0.48, [0.0, 2.15]),
                sash(&[3.65], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(1.8),
            &[sash(&[4.5, 7.5], 0.46, [0.65, 2.55]), sash(&[6.0], 0.36, [3.65, 4.75])],
        ),
        (On::Right(9.2), &[sash(&[6.0], 0.36, [3.65, 4.75])]),
        (On::Front(9.0), &[sash(&[3.7], 0.36, [3.65, 4.67])]),
        (
            On::Back(13.6),
            &[sash(&[3.7], 0.46, [0.65, 2.55]), sash(&[3.7], 0.36, [3.65, 4.67])],
        ),
        (On::Left(1.8), &[sash(&[11.3], 0.46, [0.65, 2.55])]),
        (On::Back(15.4), &[hole(Kind::Glazed, &[7.5], 0.45, [0.0, 2.1])]),
        (On::Left(5.6), &[sash(&[14.5], 0.46, [0.65, 2.45])]),
        (On::Right(9.4), &[sash(&[10.6, 13.8], 0.46, [0.65, 2.45])]),
    ],
    porches: &[
        Porch {
            deck: [1.8, 0.3, 9.2, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [2.1, 0.6],
                [4.37, 0.6],
                [5.45, 0.6],
                [7.55, 0.6],
                [8.9, 0.6],
                [2.1, 2.9],
            ],
            rails: &[
                &[[2.3, 0.6], [4.17, 0.6]],
                &[[4.57, 0.6], [5.25, 0.6]],
                &[[7.75, 0.6], [8.7, 0.6]],
                &[[2.1, 0.8], [2.1, 2.7]],
            ],
            steps: &[([6.5, 0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.7, 15.4, 8.3, 16.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.5, 16.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [11.8, 4.3],
        half: [0.5, 0.4],
        top: 6.9,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.5, -1.2], [6.5, -3.6]], 1.4)],
        shrubs: &[
            ([11.0, -2.2], 0.5, 1.3, Mat::DarkLeaf),
            ([12.1, -1.1], 0.5, 1.57, Mat::DarkLeaf),
        ],
        trees: &[
            [-1112.0, 1066.5, 4.5, 8.4],
            [-1126.5, 1069.0, 1.5, 4.2],
            [-1121.5, 1069.0, 1.5, 3.3],
        ],
        lot: &[
            [-1112.1, 1053.9],
            [-1134.0, 1057.2],
            [-1132.1, 1072.3],
            [-1109.9, 1068.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
