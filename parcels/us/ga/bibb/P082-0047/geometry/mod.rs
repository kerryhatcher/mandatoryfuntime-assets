//! 1549 Coleman Avenue: a long low house under a grey hip roof.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0047"],
    address: "1549 Coleman Ave",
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

crate::home_detail!(Vec2::new(-1314.9, 1556.5));

pub static HOME: Home = Home {
    at: [-1320.80, 1565.58, -0.2],
    floor: 35.28,
    coat: Coat {
        wall: C(0xcfd6d4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x77797a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([-0.0, 2.5, 10.62, 19.31], 2.68, 0.02, Crown::Bare),
        Part::new([-0.0, 0.0, 5.2, 2.5], 2.68, 0.02, Crown::Bare),
        Part::new([-0.0, 0.0, 10.62, 19.31], 2.7, 0.35, Crown::Hip(4.96)).on(2.3),
    ],
    walls: &[
        (
            On::Front(2.5),
            &[
                hole(Kind::Glazed, &[6.5], 0.48, [0.0, 2.15]),
                sash(&[9.27], 0.46, [0.65, 2.33]),
            ],
        ),
        (
            On::Back(19.31),
            &[
                hole(Kind::Glazed, &[5.31], 0.45, [0.0, 2.1]),
                sash(&[1.77, 8.85], 0.46, [0.65, 2.33]),
            ],
        ),
        (
            On::Left(-0.0),
            &[sash(&[4.18, 7.54, 10.9, 14.27, 17.63], 0.46, [0.65, 2.33])],
        ),
        (
            On::Right(10.62),
            &[sash(&[4.18, 7.54, 10.9, 14.27, 17.63], 0.46, [0.65, 2.33])],
        ),
        (On::Front(0.0), &[sash(&[1.3, 3.9], 0.46, [0.65, 2.33])]),
        (On::Left(-0.0), &[sash(&[1.25], 0.46, [0.65, 2.33])]),
        (On::Right(5.2), &[sash(&[1.25], 0.46, [0.65, 2.33])]),
    ],
    porches: &[
        Porch {
            deck: [5.2, 0.0, 10.6, 2.5],
            y: [-0.06, 2.3],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Pier(0.12, 0.8),
            posts: &[[5.5, 0.3], [7.9, 0.3], [10.3, 0.3], [10.3, 2.4]],
            rails: &[&[[8.1, 0.3], [10.1, 0.3]], &[[10.3, 0.5], [10.3, 2.2]]],
            steps: &[([6.5, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.51, 19.31, 6.11, 20.41],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.31, 20.41], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.3, 6.0],
        half: [0.5, 0.4],
        top: 5.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-1.0, -4.2], [-0.2, -4.2], [-0.2, 18.0], [-1.0, 18.0]])],
        paths: &[(Mat::Concrete, &[[6.5, -1.5], [6.5, -6.9]], 1.4)],
        trees: &[
            [-1317.0, 1540.5, 7.0, 22.3],
            [-1319.0, 1534.0, 7.0, 21.3],
            [-1310.0, 1533.5, 3.0, 21.1],
            [-1310.5, 1544.5, 4.2, 17.0],
            [-1312.0, 1569.5, 2.5, 8.8],
        ],
        lot: &[
            [-1308.6, 1531.9],
            [-1322.1, 1532.1],
            [-1321.8, 1570.1],
            [-1308.3, 1569.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
