//! 1062 Walnut Street: a low house of 1910 under a light grey hip roof, with a deck behind.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0202"],
    address: "1062 Walnut St",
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

crate::home_detail!(Vec2::new(-870.2, -183.6));

pub static HOME: Home = Home {
    at: [-864.18, -191.78, 179.8],
    floor: 29.60,
    coat: Coat {
        wall: C(0xe4dfcf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xa2a4a4),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.1, 3.0, 11.86, 14.95], 3.2, 0.35, Crown::Hip(5.9))],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[4.4], 0.48, [0.0, 2.15]),
                sash(&[1.57, 7.45, 10.39], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(14.95),
            &[
                hole(Kind::Glazed, &[7.45], 0.45, [0.0, 2.1]),
                sash(&[1.57, 4.51, 10.39], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.1), &[sash(&[4.49, 7.48, 10.47, 13.46], 0.46, [0.65, 2.55])]),
        (
            On::Right(11.86),
            &[sash(&[4.49, 7.48, 10.47, 13.46], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.2, 6.6, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[0.4, 0.5], [3.35, 0.5], [6.3, 0.5], [0.4, 2.9], [6.3, 2.9]],
            rails: &[
                &[[0.6, 0.5], [3.15, 0.5]],
                &[[0.4, 0.7], [0.4, 2.7]],
                &[[6.3, 0.7], [6.3, 2.7]],
            ],
            steps: &[([4.4, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.65, 14.95, 8.25, 16.05],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.45, 16.05], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.4, -1.3], [4.4, -13.2]], 1.4)],
        trees: &[
            [-865.0, -166.5, 7.0, 13.6],
            [-877.0, -193.5, 2.0, 13.1],
            [-872.0, -172.5, 3.5, 12.0],
        ],
        lot: &[
            [-868.5, -205.8],
            [-881.6, -206.7],
            [-869.0, -159.7],
            [-862.9, -159.6],
            [-863.1, -198.1],
            [-863.3, -205.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
