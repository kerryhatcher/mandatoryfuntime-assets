//! 373 Orange St: a tall house of 1870 with a dark steep roof in cross gables, two brick chimneys and a flat-roofed porch with a white edge.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0003"],
    address: "373 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roof, chimneys, skylights, porch with its white edge, walk with steps, hedge, two machines at the side",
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

crate::home_detail!(Vec2::new(-896.6, 124.4));

pub static HOME: Home = Home {
    at: [-883.74, 126.97, -105.7],
    floor: 42.12,
    coat: Coat {
        wall: C(0xe2ddd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d5055),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.95, 10.8, 23.4], 7.6, 0.35, Crown::Hip(12.2)),
        Part::new([0.6, 2.85, 5.2, 9.0], 7.6, 0.35, Crown::Deep(11.6)).on(7.2),
        Part::new([6.0, 9.0, 11.3, 14.4], 7.6, 0.35, Crown::Wide(11.8)).on(7.2),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[1.8, 9.0], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Back(23.4),
            &[
                hole(Kind::Glazed, &[5.4], 0.45, [0.0, 2.1]),
                sash(&[1.8, 9.0], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[1.8, 5.4, 9.0], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.41, 7.33, 10.25, 13.18, 16.1, 19.02, 21.94], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.41, 7.33, 10.25, 13.18, 16.1, 19.02, 21.94], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(10.8),
            &[
                sash(&[4.41, 7.33, 10.25, 13.18, 16.1, 19.02, 21.94], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.41, 7.33, 10.25, 13.18, 16.1, 19.02, 21.94], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.4, 12.0, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.9, 0.7],
                [3.6, 0.7],
                [4.55, 0.7],
                [6.65, 0.7],
                [9.0, 0.7],
                [11.7, 0.7],
                [0.9, 2.85],
                [11.7, 2.85],
            ],
            rails: &[
                &[[1.1, 0.7], [3.4, 0.7]],
                &[[3.8, 0.7], [4.35, 0.7]],
                &[[6.85, 0.7], [8.8, 0.7]],
                &[[9.2, 0.7], [11.5, 0.7]],
                &[[0.9, 0.9], [0.9, 2.65]],
                &[[11.7, 0.9], [11.7, 2.65]],
            ],
            steps: &[([5.6, 0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.6, 23.4, 6.2, 24.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.4, 24.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [7.0, 13.2],
            half: [0.5, 0.4],
            top: 13.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.9, 16.7],
            half: [0.5, 0.4],
            top: 13.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.6, -1.1], [5.6, -7.0]], 1.4)],
        trees: &[[-898.0, 116.0, 3.0, 7.4], [-884.5, 112.5, 3.0, 4.6]],
        lot: &[
            [-882.4, 110.8],
            [-919.2, 121.6],
            [-917.2, 128.0],
            [-915.5, 129.4],
            [-912.4, 128.6],
            [-911.0, 133.4],
            [-878.4, 124.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
