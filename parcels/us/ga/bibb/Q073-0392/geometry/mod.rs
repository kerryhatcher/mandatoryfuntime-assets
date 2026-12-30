//! 796 Monroe St: a small house of 1920 with roofs of grey shingle and bluish metal and a deck behind.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0392"],
    address: "796 Monroe St",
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

crate::home_detail!(Vec2::new(-1107.4, 932.1));

pub static HOME: Home = Home {
    at: [-1117.22, 929.36, 76.6],
    floor: 26.01,
    coat: Coat {
        wall: C(0xdcd8cc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7f90a2),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.8, 3.0, 6.1, 9.0], 2.9, 0.35, Crown::Deep(4.7)),
        Part::new([0.0, 9.0, 8.0, 15.7], 2.9, 0.35, Crown::Wide(4.6)),
    ],
    walls: &[
        (On::Front(3.0), &[hole(Kind::Glazed, &[4.6], 0.48, [0.0, 2.15])]),
        (On::Left(1.8), &[sash(&[4.5, 7.5], 0.46, [0.65, 2.55])]),
        (On::Right(6.1), &[sash(&[4.5, 7.5], 0.46, [0.65, 2.55])]),
        (On::Front(9.0), &[sash(&[0.8, 7.0], 0.46, [0.65, 2.55])]),
        (
            On::Back(15.7),
            &[
                hole(Kind::Glazed, &[4.0], 0.45, [0.0, 2.1]),
                sash(&[1.33, 6.67], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.0), &[sash(&[10.68, 14.02], 0.46, [0.65, 2.55])]),
        (On::Right(8.0), &[sash(&[10.68, 14.02], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [1.8, 0.0, 6.1, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[2.1, 0.3], [5.8, 0.3], [2.1, 2.9], [5.8, 2.9]],
            rails: &[&[[2.1, 0.5], [2.1, 2.7]], &[[5.8, 0.5], [5.8, 2.7]]],
            steps: &[([4.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.2, 15.7, 4.8, 16.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.0, 16.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.6, -1.5], [4.6, -4.15]], 1.4)],
        shrubs: &[
            ([7.7, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([1.1, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([2.2, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([8.8, 1.1], 0.5, 0.6, Mat::DarkLeaf),
        ],
        lot: &[
            [-1100.5, 926.2],
            [-1122.4, 931.2],
            [-1121.4, 934.8],
            [-1104.0, 943.9],
            [-1096.8, 942.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
