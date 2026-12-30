//! 1691 Coleman Avenue: a large low house with many gables at the corner of Johnson Avenue.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0565"],
    address: "1691 Coleman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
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

crate::home_detail!(Vec2::new(-1467.2, 1555.0));

pub static HOME: Home = Home {
    at: [-1473.31, 1566.60, -0.4],
    floor: 39.08,
    coat: Coat {
        wall: C(0xe2dcc9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xa3917e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.94, 3.6, 13.8, 19.6], 3.4, 0.35, Crown::Hip(7.2)),
        Part::new([9.2, 0.0, 13.8, 3.6], 3.5, 0.35, Crown::Deep(5.2)),
        Part::new([8.6, 19.6, 13.8, 24.0], 3.4, 0.35, Crown::Deep(5.4)),
        Part::new([0.94, 19.6, 8.6, 24.0], 2.9, 0.35, Crown::Shed(On::Front(0.0), 3.6)),
    ],
    walls: &[
        (
            On::Front(3.6),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[2.31, 5.04], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.94),
            &[sash(&[5.2, 8.4, 11.6, 14.8, 18.0], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(13.8),
            &[sash(&[5.2, 8.4, 11.6, 14.8, 18.0], 0.46, [0.65, 2.75])],
        ),
        (On::Front(0.0), &[sash(&[11.5], 0.46, [0.65, 2.75])]),
        (On::Left(9.2), &[sash(&[1.8], 0.46, [0.65, 2.75])]),
        (On::Right(13.8), &[sash(&[1.8], 0.46, [0.65, 2.75])]),
        (On::Front(19.6), &[sash(&[11.2], 0.36, [3.75, 4.5])]),
        (
            On::Back(24.0),
            &[sash(&[9.9, 12.5], 0.46, [0.65, 2.75]), sash(&[11.2], 0.36, [3.75, 4.5])],
        ),
        (On::Right(13.8), &[sash(&[21.8], 0.46, [0.65, 2.75])]),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[6.69], 0.45, [0.0, 2.1]),
                sash(&[2.85], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.94), &[sash(&[21.8], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.94, 0.1, 9.2, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[1.24, 0.4], [3.79, 0.4], [6.35, 0.4], [8.9, 0.4], [1.24, 3.5]],
            rails: &[
                &[[1.44, 0.4], [3.59, 0.4]],
                &[[3.99, 0.4], [6.15, 0.4]],
                &[[1.24, 0.6], [1.24, 3.3]],
            ],
            steps: &[([8.0, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.8, 2.1, 15.8, 9.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[14.1, 2.4], [15.5, 2.4], [15.5, 5.75], [15.5, 9.1], [14.1, 8.9]],
            rails: &[
                &[[14.3, 2.4], [15.3, 2.4]],
                &[[15.5, 2.6], [15.5, 5.55]],
                &[[15.5, 5.95], [15.5, 8.9]],
                &[[14.3, 8.9], [15.3, 8.9]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.89, 24.0, 7.49, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.69, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.0, 6.0],
            half: [0.5, 0.4],
            top: 6.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.6, 11.8],
            half: [0.5, 0.4],
            top: 7.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[7.8, 25.2], [15.2, 25.2], [15.2, 30.0], [7.8, 30.0]])],
        paths: &[(Mat::Concrete, &[[8.0, -1.4], [8.0, -5.05]], 1.4)],
        lot: &[
            [-1457.2, 1536.3],
            [-1474.6, 1536.3],
            [-1474.8, 1572.8],
            [-1456.5, 1571.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
