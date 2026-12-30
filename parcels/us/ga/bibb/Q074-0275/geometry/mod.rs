//! 941 Magnolia St: a house of about 1900 with a steep roof in hips and gables, a white flat roof over its porch, brick chimneys and a walk of bricks.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0275"],
    address: "941 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White porch roof, chimneys, walk of bricks, red-roofed shed near by",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-585.3, 198.7));

pub static HOME: Home = Home {
    at: [-584.71, 209.95, -32.3],
    floor: 13.84,
    coat: Coat {
        wall: C(0xe6e0d0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x83796d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.3, 4.6, 9.5, 16.8], 6.4, 0.35, Crown::Hip(9.8)),
        Part::new([0.3, 16.8, 9.5, 19.2], 2.8, 0.12, Crown::Flat(0.0)),
        Part::new([5.0, 4.54, 9.2, 10.0], 6.4, 0.35, Crown::Deep(9.0)).on(6.0),
    ],
    walls: &[
        (
            On::Front(4.6),
            &[
                hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15]),
                sash(&[1.83, 4.9, 7.97], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(16.8),
            &[sash(&[1.83, 4.9, 7.97], 0.46, [3.95, 5.7]).panes([2, 1])],
        ),
        (
            On::Left(0.3),
            &[
                sash(&[6.12, 9.18, 12.23, 15.28], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[6.12, 9.18, 12.23, 15.28], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.5),
            &[
                sash(&[6.12, 9.18, 12.23, 15.28], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[6.12, 9.18, 12.23, 15.28], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Back(19.2),
            &[
                hole(Kind::Glazed, &[4.9], 0.45, [0.0, 2.1]),
                sash(&[1.83, 7.97], 0.46, [0.65, 2.45]).panes([2, 1]),
            ],
        ),
        (On::Left(0.3), &[sash(&[18.0], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (On::Right(9.5), &[sash(&[18.0], 0.46, [0.65, 2.45]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.6, 9.8, 4.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.6, 0.9],
                [2.35, 0.9],
                [4.45, 0.9],
                [6.53, 0.9],
                [9.5, 0.9],
                [0.6, 4.5],
                [9.5, 4.5],
            ],
            rails: &[
                &[[0.8, 0.9], [2.15, 0.9]],
                &[[4.65, 0.9], [6.33, 0.9]],
                &[[6.73, 0.9], [9.3, 0.9]],
                &[[0.6, 1.1], [0.6, 4.3]],
                &[[9.5, 1.1], [9.5, 4.3]],
            ],
            steps: &[([3.4, 0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.1, 19.2, 5.7, 20.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.9, 20.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.2, 10.2],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.6, 10.6],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[3.4, -1.0], [3.4, -7.0]], 1.8)],
        shrubs: &[([1.1, -1.1], 0.5, 1.44, Mat::DarkLeaf)],
        trees: &[[-579.5, 198.5, 1.5, 12.5]],
        lot: &[
            [-586.5, 187.0],
            [-595.6, 192.7],
            [-584.0, 211.2],
            [-578.5, 207.9],
            [-573.8, 204.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
