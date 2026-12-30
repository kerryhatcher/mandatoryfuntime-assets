//! 881 Tatnall St: a low house of 1918 with a gabled wing at its right and a porch beside it.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0462"],
    address: "881 Tatnall St",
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

crate::home_detail!(Vec2::new(-1121.2, 1046.3));

pub static HOME: Home = Home {
    at: [-1116.50, 1050.87, -98.2],
    floor: 27.04,
    coat: Coat {
        wall: C(0xdedacb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x6b5a52),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([6.7, -0.3, 11.9, 11.6], 3.3, 0.35, Crown::Deep(5.8)),
        Part::new([0.0, 3.0, 6.7, 8.5], 3.3, 0.35, Crown::Wide(5.7)),
        Part::new([0.0, 8.5, 6.7, 13.0], 2.8, 0.35, Crown::Shed(On::Back(0.0), 3.9)),
    ],
    walls: &[
        (
            On::Front(-0.3),
            &[sash(&[8.0, 10.6], 0.46, [0.65, 2.55]), sash(&[9.3], 0.36, [3.65, 4.67])],
        ),
        (
            On::Back(11.6),
            &[sash(&[8.0, 10.6], 0.46, [0.65, 2.55]), sash(&[9.3], 0.36, [3.65, 4.67])],
        ),
        (On::Left(6.7), &[sash(&[1.3], 0.46, [0.65, 2.55])]),
        (On::Right(11.9), &[sash(&[1.19, 4.16, 7.14, 10.11], 0.46, [0.65, 2.55])]),
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[1.68], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.38, 7.12], 0.46, [0.65, 2.55]),
                sash(&[5.75], 0.36, [3.65, 4.62]),
            ],
        ),
        (On::Right(6.7), &[sash(&[5.75], 0.36, [3.65, 4.62])]),
        (
            On::Back(13.0),
            &[
                hole(Kind::Glazed, &[5.03], 0.45, [0.0, 2.1]),
                sash(&[1.68], 0.46, [0.65, 2.45]),
            ],
        ),
        (On::Left(0.0), &[sash(&[10.75], 0.46, [0.65, 2.45])]),
        (On::Right(6.7), &[sash(&[12.25], 0.46, [0.65, 2.45])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.3, 6.7, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.3, 0.0], [3.35, 0.0], [6.4, 0.0], [0.3, 2.9]],
            rails: &[&[[0.5, 0.0], [3.15, 0.0]], &[[0.3, 0.2], [0.3, 2.7]]],
            steps: &[([5.0, -0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.23, 13.0, 5.83, 14.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.03, 14.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -1.8], [5.0, -4.2]], 1.4)],
        coolers: &[[9.9, 12.3]],
        trees: &[[-1116.5, 1043.5, 1.5, 5.4], [-1136.0, 1041.5, 2.0, 2.7]],
        lot: &[
            [-1114.5, 1038.5],
            [-1136.1, 1041.2],
            [-1134.0, 1057.2],
            [-1112.1, 1053.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
