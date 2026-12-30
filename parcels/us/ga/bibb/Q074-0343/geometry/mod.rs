//! 474 Spring St: a house of about 1890 under a tall hipped roof, with a small porch behind and a fence of red-brown boards.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0343"],
    address: "474 Spring St",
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

crate::home_detail!(Vec2::new(-485.8, 273.2));

pub static HOME: Home = Home {
    at: [-494.97, 267.69, 91.0],
    floor: 22.76,
    coat: Coat {
        wall: C(0xe2ddcf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x5f6368),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.8, 2.0, 9.0, 15.0], 7.0, 0.35, Crown::Hip(9.8)),
        Part::new([4.2, 15.0, 7.5, 19.1], 2.4, 0.35, Crown::Shed(On::Front(0.0), 3.0)),
    ],
    walls: &[
        (
            On::Front(2.0),
            &[
                hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15]),
                sash(&[4.9, 7.63], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(15.0),
            &[
                sash(&[2.4, 8.2], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.17, 4.9, 7.63], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[3.62, 6.88, 10.12, 13.38], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.62, 6.88, 10.12, 13.38], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.0),
            &[
                sash(&[3.62, 6.88, 10.12, 13.38], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.62, 6.88, 10.12, 13.38], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (On::Back(19.1), &[hole(Kind::Glazed, &[5.85], 0.45, [0.0, 2.1])]),
        (On::Left(4.2), &[sash(&[17.05], 0.42, [0.65, 2.05]).panes([2, 1])]),
        (On::Right(7.5), &[sash(&[17.05], 0.42, [0.65, 2.05]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.2, 9.0, 2.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [1.1, 0.5],
                [1.95, 0.5],
                [4.05, 0.5],
                [6.17, 0.5],
                [8.7, 0.5],
                [1.1, 1.9],
                [8.7, 1.9],
            ],
            rails: &[
                &[[1.3, 0.5], [1.75, 0.5]],
                &[[4.25, 0.5], [5.97, 0.5]],
                &[[6.37, 0.5], [8.5, 0.5]],
                &[[1.1, 0.7], [1.1, 1.7]],
                &[[8.7, 0.7], [8.7, 1.7]],
            ],
            steps: &[([3.0, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.05, 19.1, 6.65, 20.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.85, 20.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, -1.3], [3.0, -4.88]], 1.4)],
        shrubs: &[
            ([6.6, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([-1.1, -2.2], 0.5, 1.6, Mat::DarkLeaf),
        ],
        trees: &[[-497.0, 278.0, 3.5, 11.5], [-478.5, 277.0, 1.5, 4.5]],
        lot: &[[-478.0, 265.1], [-499.9, 265.6], [-499.8, 278.0], [-477.7, 278.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
