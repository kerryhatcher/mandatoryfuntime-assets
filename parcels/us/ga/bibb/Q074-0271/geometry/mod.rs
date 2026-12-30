//! 975 Magnolia St: a deep narrow house of 1918 with a dark hipped roof and steps under a pale porch roof.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0271"],
    address: "975 Magnolia St",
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

crate::home_detail!(Vec2::new(-649.3, 232.7));

pub static HOME: Home = Home {
    at: [-648.87, 243.84, -34.0],
    floor: 18.96,
    coat: Coat {
        wall: C(0xe2ddd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d5054),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.7, 3.6, 9.1, 17.4], 5.4, 0.35, Crown::Hip(7.7)),
        Part::new([0.7, 17.4, 9.1, 22.3], 2.4, 0.35, Crown::Shed(On::Front(0.0), 3.2)),
        Part::new([9.1, 5.7, 11.4, 15.4], 2.8, 0.35, Crown::Shed(On::Left(0.0), 3.8)),
    ],
    walls: &[
        (
            On::Front(3.6),
            &[
                hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15]),
                sash(&[4.9, 7.7], 0.46, [0.65, 2.3]).panes([2, 1]),
            ],
        ),
        (
            On::Back(17.4),
            &[sash(&[2.1, 4.9, 7.7], 0.46, [3.45, 4.95]).panes([2, 1])],
        ),
        (
            On::Left(0.7),
            &[
                sash(&[5.33, 8.78, 12.22, 15.67], 0.46, [0.65, 2.3]).panes([2, 1]),
                sash(&[5.33, 8.78, 12.22, 15.67], 0.46, [3.45, 4.95]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[4.6, 16.4], 0.46, [0.65, 2.3]).panes([2, 1]),
                sash(&[4.6, 16.4], 0.46, [3.45, 4.95]).panes([2, 1]),
            ],
        ),
        (
            On::Back(22.3),
            &[
                hole(Kind::Glazed, &[4.9], 0.45, [0.0, 2.1]),
                sash(&[2.1, 7.7], 0.42, [0.65, 2.05]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.7),
            &[sash(&[18.62, 21.07], 0.42, [0.65, 2.05]).panes([2, 1])],
        ),
        (
            On::Right(9.1),
            &[sash(&[18.62, 21.07], 0.42, [0.65, 2.05]).panes([2, 1])],
        ),
        (On::Front(5.7), &[sash(&[10.25], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (On::Back(15.4), &[sash(&[10.25], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (
            On::Right(11.4),
            &[sash(&[7.32, 10.55, 13.78], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.7, 0.2, 9.1, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Square(0.12),
            posts: &[
                [1.0, 0.5],
                [1.95, 0.5],
                [4.05, 0.5],
                [6.2, 0.5],
                [8.8, 0.5],
                [1.0, 3.5],
                [8.8, 3.5],
            ],
            rails: &[
                &[[1.2, 0.5], [1.75, 0.5]],
                &[[4.25, 0.5], [6.0, 0.5]],
                &[[6.4, 0.5], [8.6, 0.5]],
                &[[1.0, 0.7], [1.0, 3.3]],
                &[[8.8, 0.7], [8.8, 3.3]],
            ],
            steps: &[([3.0, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.1, 22.3, 5.7, 23.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.9, 23.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, -1.3], [3.0, -12.45]], 1.4)],
        trees: &[
            [-659.0, 210.0, 3.0, 18.4],
            [-665.0, 207.0, 2.5, 18.3],
            [-670.0, 205.5, 2.5, 14.3],
            [-665.5, 202.5, 2.5, 14.2],
            [-667.5, 212.5, 3.5, 9.8],
        ],
        lot: &[[-663.9, 199.3], [-674.8, 205.4], [-646.8, 249.0], [-636.4, 242.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
