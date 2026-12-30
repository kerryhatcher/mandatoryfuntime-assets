//! 983 Magnolia St: a narrow house of about 1900 with a steep roof along its lot and low wings behind, half behind a tree.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0270"],
    address: "983 Magnolia St",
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

crate::home_detail!(Vec2::new(-660.9, 236.7));

pub static HOME: Home = Home {
    at: [-658.62, 248.62, -31.7],
    floor: 19.24,
    coat: Coat {
        wall: C(0xdfdacb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8f9293),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.2, 2.0, 8.0, 12.0], 5.6, 0.35, Crown::Hip(8.9)),
        Part::new([1.2, 12.0, 8.0, 23.1], 3.4, 0.35, Crown::Deep(5.6)),
    ],
    walls: &[
        (
            On::Front(2.0),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[2.9], 0.46, [0.65, 2.4]).panes([2, 1]),
            ],
        ),
        (On::Back(12.0), &[sash(&[2.9, 6.3], 0.46, [3.55, 5.15]).panes([2, 1])]),
        (
            On::Left(1.2),
            &[
                sash(&[3.67, 7.0, 10.33], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[3.67, 7.0, 10.33], 0.46, [3.55, 5.15]).panes([2, 1]),
            ],
        ),
        (
            On::Right(8.0),
            &[
                sash(&[3.67, 7.0, 10.33], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[3.67, 7.0, 10.33], 0.46, [3.55, 5.15]).panes([2, 1]),
            ],
        ),
        (
            On::Back(23.1),
            &[
                hole(Kind::Glazed, &[6.3], 0.45, [0.0, 2.1]),
                sash(&[2.9], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.6], 0.36, [3.75, 4.61]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.2),
            &[sash(&[13.39, 16.16, 18.94, 21.71], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(8.0),
            &[sash(&[13.39, 16.16, 18.94, 21.71], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.2, -0.4, 8.0, 2.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.12),
            posts: &[[1.5, -0.1], [4.6, -0.1], [7.7, -0.1], [1.5, 1.9], [7.7, 1.9]],
            rails: &[
                &[[1.7, -0.1], [4.4, -0.1]],
                &[[1.5, 0.1], [1.5, 1.7]],
                &[[7.7, 0.1], [7.7, 1.7]],
            ],
            steps: &[([6.2, -0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.5, 23.1, 7.1, 24.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.3, 24.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -1.9], [6.2, -13.55]], 1.4)],
        trees: &[
            [-659.0, 250.0, 5.3, 15.3],
            [-667.5, 237.0, 3.0, 15.4],
            [-673.0, 228.5, 2.5, 4.5],
            [-679.0, 219.5, 2.5, 3.5],
        ],
        lot: &[[-674.8, 205.4], [-684.9, 211.1], [-656.9, 255.0], [-646.8, 249.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
