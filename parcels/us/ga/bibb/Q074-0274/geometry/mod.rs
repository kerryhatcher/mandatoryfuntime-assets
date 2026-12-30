//! 949 Magnolia St: a small narrow house with a tall gable to the street and a low roof over its porch.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0274"],
    address: "949 Magnolia St",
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

crate::home_detail!(Vec2::new(-596.6, 205.4));

pub static HOME: Home = Home {
    at: [-597.37, 213.14, -31.3],
    floor: 16.14,
    coat: Coat {
        wall: C(0xdfd8c8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4e5156),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.9, 2.4, 8.8, 11.0], 5.8, 0.35, Crown::Deep(8.9)),
        Part::new([0.9, 11.0, 8.8, 13.7], 2.4, 0.35, Crown::Shed(On::Front(0.0), 3.4)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[2.22, 4.85], 0.46, [0.65, 2.5]).panes([2, 1]),
                sash(&[4.85], 0.36, [6.15, 7.25]).panes([2, 1]),
            ],
        ),
        (
            On::Back(11.0),
            &[
                sash(&[2.22, 4.85, 7.48], 0.46, [3.65, 5.35]).panes([2, 1]),
                sash(&[4.85], 0.36, [6.15, 7.25]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.9),
            &[
                sash(&[3.83, 6.7, 9.57], 0.46, [0.65, 2.5]).panes([2, 1]),
                sash(&[3.83, 6.7, 9.57], 0.46, [3.65, 5.35]).panes([2, 1]),
            ],
        ),
        (
            On::Right(8.8),
            &[
                sash(&[3.83, 6.7, 9.57], 0.46, [0.65, 2.5]).panes([2, 1]),
                sash(&[3.83, 6.7, 9.57], 0.46, [3.65, 5.35]).panes([2, 1]),
            ],
        ),
        (
            On::Back(13.7),
            &[
                hole(Kind::Glazed, &[4.85], 0.45, [0.0, 2.1]),
                sash(&[2.22, 7.48], 0.42, [0.65, 2.05]).panes([2, 1]),
            ],
        ),
        (On::Left(0.9), &[sash(&[12.35], 0.42, [0.65, 2.05]).panes([2, 1])]),
        (On::Right(8.8), &[sash(&[12.35], 0.42, [0.65, 2.05]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.9, 0.0, 8.8, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.12),
            posts: &[[1.2, 0.3], [3.63, 0.3], [6.07, 0.3], [8.5, 0.3], [1.2, 2.3], [8.5, 2.3]],
            rails: &[
                &[[1.4, 0.3], [3.43, 0.3]],
                &[[3.83, 0.3], [5.87, 0.3]],
                &[[1.2, 0.5], [1.2, 2.1]],
                &[[8.5, 0.5], [8.5, 2.1]],
            ],
            steps: &[([7.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.05, 13.7, 5.65, 14.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[4.11, 13.75], [4.11, 14.74], [5.59, 14.74], [5.59, 13.75]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.4, -1.5], [7.4, -11.4]], 1.4)],
        trees: &[[-595.5, 213.5, 2.0, 4.8], [-589.5, 209.5, 1.5, 5.2]],
        lot: &[[-595.6, 192.7], [-606.0, 199.1], [-595.3, 216.2], [-584.9, 209.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
