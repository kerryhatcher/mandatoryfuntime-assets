//! 1469 Oglethorpe St: a low house of 1947 under big trees, with a walk of bricks through the shrubs at its door.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0372"],
    address: "1469 Oglethorpe St",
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

crate::home_detail!(Vec2::new(-1214.4, 1229.4));

pub static HOME: Home = Home {
    at: [-1223.02, 1237.42, 2.4],
    floor: 30.30,
    coat: Coat {
        wall: C(0xe6e4dc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4a4d50),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.4, 1.8, 13.8, 14.0], 3.1, 0.35, Crown::Hip(5.4)),
        Part::new([6.8, 14.0, 13.8, 18.4], 2.6, 0.35, Crown::Deep(4.4)),
        Part::new([0.1, 1.8, 2.4, 7.3], 2.8, 0.35, Crown::Shed(On::Right(0.0), 3.6)),
    ],
    walls: &[
        (
            On::Front(1.8),
            &[
                hole(Kind::Glazed, &[8.8], 0.48, [0.0, 2.15]),
                sash(&[3.83, 6.68, 12.38], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (On::Back(14.0), &[sash(&[4.5], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Left(2.4), &[sash(&[8.9, 12.3], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Right(13.8),
            &[sash(&[3.33, 6.37, 9.43, 12.47], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Back(18.4),
            &[
                hole(Kind::Glazed, &[12.05], 0.45, [0.0, 2.1]),
                sash(&[8.55], 0.42, [0.65, 2.25]).panes([3, 2]),
            ],
        ),
        (On::Left(6.8), &[sash(&[16.2], 0.42, [0.65, 2.25]).panes([3, 2])]),
        (On::Right(13.8), &[sash(&[16.2], 0.42, [0.65, 2.25]).panes([3, 2])]),
        (On::Front(1.8), &[sash(&[1.25], 0.46, [0.65, 2.45]).panes([3, 2])]),
        (On::Back(7.3), &[sash(&[1.25], 0.46, [0.65, 2.45]).panes([3, 2])]),
        (On::Left(0.1), &[sash(&[3.17, 5.92], 0.46, [0.65, 2.45]).panes([3, 2])]),
    ],
    porches: &[
        Porch {
            deck: [6.5, 0.0, 11.1, 1.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[6.8, 0.3], [10.8, 0.3], [6.8, 1.7], [10.8, 1.7]],
            rails: &[&[[6.8, 0.5], [6.8, 1.5]], &[[10.8, 0.5], [10.8, 1.5]]],
            steps: &[([8.8, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.25, 18.4, 12.85, 19.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.05, 19.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.6, 4.2],
        half: [0.5, 0.4],
        top: 5.6,
        ink: C(0xe8e6e0),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.8, -1.6], [9.2, -4.0], [9.0, -10.4]], 1.3)],
        shrubs: &[
            ([5.4, -0.8], 0.7, 1.0, Mat::DarkLeaf),
            ([3.8, -0.6], 0.7, 1.0, Mat::DarkLeaf),
            ([12.4, -0.7], 0.8, 1.1, Mat::DarkLeaf),
            ([7.2, -3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([10.9, -4.2], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1206.0, 1224.5, 5.2, 20.0],
            [-1206.5, 1207.0, 7.0, 18.7],
            [-1219.5, 1240.5, 3.5, 7.8],
        ],
        lot: &[
            [-1205.2, 1199.6],
            [-1223.0, 1200.2],
            [-1223.0, 1247.6],
            [-1204.4, 1247.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
