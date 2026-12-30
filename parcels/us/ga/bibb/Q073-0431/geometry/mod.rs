//! 1391 Chestnut St: a new house with a dark hip roof in two parts, a drive and a deck at its side.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0431"],
    address: "1391 Chestnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Walls, windows, doors and heights: no photo was found and the house is newer than the lidar",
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

crate::home_detail!(Vec2::new(-1087.5, 1053.0));

pub static HOME: Home = Home {
    at: [-1080.16, 1060.62, -99.8],
    floor: 28.02,
    coat: Coat {
        wall: C(0xdfe1dd),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d5055),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.8, 13.3, 11.3], 2.88, 0.02, Crown::Bare),
        Part::new([0.0, 1.2, 4.4, 2.8], 2.88, 0.02, Crown::Bare),
        Part::new([8.4, 1.2, 13.3, 2.8], 2.88, 0.02, Crown::Bare),
        Part::new([0.0, 1.2, 13.3, 11.3], 2.9, 0.35, Crown::Hip(5.6)).on(2.5),
        Part::new([13.3, 2.2, 18.4, 9.6], 2.8, 0.35, Crown::Hip(4.6)),
    ],
    walls: &[
        (On::Front(2.8), &[hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(11.3),
            &[
                hole(Kind::Glazed, &[8.31], 0.45, [0.0, 2.1]),
                sash(&[1.66, 4.99, 11.64], 0.46, [0.65, 2.53]),
            ],
        ),
        (On::Left(0.0), &[sash(&[4.22, 7.05, 9.88], 0.46, [0.65, 2.53])]),
        (On::Right(13.3), &[sash(&[10.45], 0.46, [0.65, 2.53])]),
        (On::Front(1.2), &[sash(&[2.2], 0.46, [0.65, 2.53])]),
        (On::Left(0.0), &[sash(&[2.0], 0.46, [0.65, 2.53])]),
        (On::Right(4.4), &[sash(&[2.0], 0.46, [0.65, 2.53])]),
        (On::Front(1.2), &[sash(&[9.62, 12.08], 0.46, [0.65, 2.53])]),
        (On::Left(8.4), &[sash(&[2.0], 0.46, [0.65, 2.53])]),
        (On::Front(2.2), &[sash(&[14.57, 17.12], 0.46, [0.65, 2.45])]),
        (On::Back(9.6), &[sash(&[14.57, 17.12], 0.46, [0.65, 2.45])]),
        (On::Right(18.4), &[sash(&[4.05, 7.75], 0.46, [0.65, 2.45])]),
    ],
    porches: &[
        Porch {
            deck: [4.4, 1.2, 8.4, 2.8],
            y: [-0.06, 2.5],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[4.7, 1.5], [8.1, 1.5]],
            steps: &[([6.4, 1.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.51, 11.3, 9.11, 12.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.31, 12.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [18.4, 3.6, 21.0, 7.6],
            y: [-0.12, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([19.7, 7.6], On::Back(0.0), 1.2, Mat::Concrete)],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-7.0, 0.4], [-0.6, 0.4], [-0.6, 3.4], [-7.0, 3.4]])],
        paths: &[(Mat::Concrete, &[[6.4, -0.3], [6.4, -3.7]], 1.4)],
        shrubs: &[
            ([16.5, -1.1], 0.5, 1.32, Mat::DarkLeaf),
            ([17.6, 0.0], 0.5, 1.6, Mat::DarkLeaf),
            ([17.6, 1.1], 0.5, 1.12, Mat::DarkLeaf),
            ([17.6, -1.1], 0.5, 1.6, Mat::DarkLeaf),
        ],
        coolers: &[[-0.9, 9.1], [-1.2, 7.7], [-1.5, 6.2]],
        trees: &[[-1081.5, 1039.5, 5.0, 15.0]],
        lot: &[
            [-1081.9, 1034.0],
            [-1098.7, 1036.6],
            [-1092.8, 1067.4],
            [-1076.7, 1064.6],
            [-1077.0, 1059.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
