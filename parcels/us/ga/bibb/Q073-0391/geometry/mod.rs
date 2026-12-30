//! 774 Monroe St: two narrow wings of 1918 side by side with a low link between them, among old trees.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0391"],
    address: "774 Monroe St",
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
    also: &[Vec2::new(-1112.8, 924.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1112.9, 915.6));

pub static HOME: Home = Home {
    at: [-1121.66, 914.08, 79.1],
    floor: 26.02,
    coat: Coat {
        wall: C(0xd6d2c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86867f),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.4, 5.3, 15.2], 2.88, 0.02, Crown::Bare),
        Part::new([0.0, 0.0, 5.3, 15.2], 2.9, 0.35, Crown::Deep(4.6)).on(2.5),
        Part::new([8.7, 0.2, 13.9, 14.3], 2.8, 0.35, Crown::Deep(4.6)),
        Part::new([5.3, 8.0, 8.7, 11.1], 2.5, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[2.6], 0.48, [0.0, 2.15]),
                sash(&[1.32, 3.97], 0.46, [0.65, 2.53]),
            ],
        ),
        (
            On::Back(15.2),
            &[
                hole(Kind::Glazed, &[3.97], 0.45, [0.0, 2.1]),
                sash(&[1.32], 0.46, [0.65, 2.53]),
            ],
        ),
        (On::Left(0.0), &[sash(&[4.0, 7.2, 10.4, 13.6], 0.46, [0.65, 2.53])]),
        (On::Right(5.3), &[sash(&[3.75, 6.45, 13.1], 0.46, [0.65, 2.53])]),
        (On::Front(0.2), &[sash(&[10.0, 12.6], 0.46, [0.65, 2.45])]),
        (On::Back(14.3), &[sash(&[10.0, 12.6], 0.46, [0.65, 2.45])]),
        (On::Left(8.7), &[sash(&[2.1, 5.9, 12.65], 0.46, [0.65, 2.45])]),
        (
            On::Right(13.9),
            &[sash(&[1.61, 4.43, 7.25, 10.07, 12.89], 0.46, [0.65, 2.45])],
        ),
        (On::Front(8.0), &[sash(&[7.0], 0.42, [0.65, 2.15])]),
        (On::Back(11.1), &[sash(&[7.0], 0.42, [0.65, 2.15])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 5.3, 2.4],
            y: [-0.06, 2.5],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[0.3, 0.3], [1.55, 0.3], [3.65, 0.3], [5.0, 0.3], [0.3, 2.3], [5.0, 2.3]],
            rails: &[
                &[[0.5, 0.3], [1.35, 0.3]],
                &[[3.85, 0.3], [4.8, 0.3]],
                &[[0.3, 0.5], [0.3, 2.1]],
                &[[5.0, 0.5], [5.0, 2.1]],
            ],
            steps: &[([2.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.17, 15.2, 4.77, 16.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.97, 16.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.6, -1.5], [2.6, -4.65]], 1.4)],
        shrubs: &[
            ([11.0, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([12.1, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([13.2, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([14.3, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([9.9, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([7.7, 0.0], 0.5, 1.6, Mat::DarkLeaf),
            ([6.6, -1.1], 0.5, 1.44, Mat::DarkLeaf),
            ([12.1, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([6.6, 1.1], 0.5, 1.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-1118.5, 928.5, 2.0, 4.6],
            [-1104.5, 923.5, 1.5, 4.6],
            [-1121.5, 924.5, 2.0, 3.0],
        ],
        lot: &[[-1103.4, 909.5], [-1127.1, 914.6], [-1122.4, 931.2], [-1097.8, 925.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
