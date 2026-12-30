//! 381 Spring St: a house of about 1900 with a long hipped roof of red-brown, beside a garden with a round fountain and a curved walk.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0234"],
    address: "381 Spring St",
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

crate::home_detail!(Vec2::new(-529.1, 103.0));

pub static HOME: Home = Home {
    at: [-519.33, 107.58, -90.8],
    floor: 15.63,
    coat: Coat {
        wall: C(0xe9e4d5),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8d5446),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.2, 1.7, 9.4, 19.9], 5.6, 0.35, Crown::Hip(8.1)),
        Part::new([5.3, 19.9, 9.9, 21.1], 2.6, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.7),
            &[
                hole(Kind::Glazed, &[4.8], 0.48, [0.0, 2.15]),
                sash(&[1.73, 7.87], 0.46, [0.65, 2.4]).panes([2, 1]),
            ],
        ),
        (
            On::Back(19.9),
            &[
                sash(&[1.45, 3.95], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[1.73, 4.8, 7.87], 0.46, [3.55, 5.15]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[3.22, 6.25, 9.28, 12.32, 15.35, 18.38], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[3.22, 6.25, 9.28, 12.32, 15.35, 18.38], 0.46, [3.55, 5.15]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.4),
            &[
                sash(&[3.22, 6.25, 9.28, 12.32, 15.35, 18.38], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[3.22, 6.25, 9.28, 12.32, 15.35, 18.38], 0.46, [3.55, 5.15]).panes([2, 1]),
            ],
        ),
        (On::Back(21.1), &[hole(Kind::Glazed, &[7.6], 0.45, [0.0, 2.1])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, -0.2, 9.4, 1.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.5, 0.1], [3.37, 0.1], [6.23, 0.1], [9.1, 0.1], [0.5, 1.6], [9.1, 1.6]],
            rails: &[
                &[[0.7, 0.1], [3.17, 0.1]],
                &[[6.43, 0.1], [8.9, 0.1]],
                &[[0.5, 0.3], [0.5, 1.4]],
                &[[9.1, 0.3], [9.1, 1.4]],
            ],
            steps: &[([4.8, -0.2], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.8, 21.1, 8.4, 22.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.6, 22.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[4.8, -1.7], [4.8, -5.1]], 1.4)],
        trees: &[
            [-554.5, 99.0, 5.0, 10.4],
            [-549.5, 101.0, 7.0, 9.1],
            [-542.5, 104.0, 2.5, 8.7],
            [-560.0, 100.5, 2.0, 2.6],
        ],
        lot: &[
            [-538.9, 96.3],
            [-559.0, 96.6],
            [-560.3, 98.7],
            [-561.8, 103.7],
            [-563.2, 104.3],
            [-564.7, 105.3],
            [-565.2, 107.2],
            [-565.1, 108.5],
            [-519.0, 108.7],
            [-518.9, 96.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
