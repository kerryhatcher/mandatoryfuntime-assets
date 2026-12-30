//! 1509 Oglethorpe St: a house of 1900 with a steep roof in cross gables over two storeys, on a wide lawn that falls away behind it.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0354"],
    address: "1509 Oglethorpe St",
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

crate::home_detail!(Vec2::new(-1282.8, 1237.9));

pub static HOME: Home = Home {
    at: [-1290.15, 1243.73, 0.6],
    floor: 26.70,
    coat: Coat {
        wall: C(0xe2dccb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x6e655a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 0.7, 12.8, 11.2], 5.4, 0.35, Crown::Hip(8.8)),
        Part::new([0.2, 0.6, 5.6, 7.0], 5.4, 0.35, Crown::Deep(8.2)).on(5.0),
        Part::new([7.4, 5.0, 12.84, 10.4], 5.4, 0.35, Crown::Wide(8.0)).on(5.0),
    ],
    walls: &[
        (
            On::Front(0.7),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[1.6, 8.0, 11.2], 0.46, [0.65, 2.3]).panes([2, 1]),
                sash(&[1.6, 4.8, 8.0, 11.2], 0.46, [3.45, 4.95]).panes([2, 1]),
            ],
        ),
        (
            On::Back(11.2),
            &[
                hole(Kind::Glazed, &[8.0], 0.45, [0.0, 2.1]),
                sash(&[1.6, 4.8, 11.2], 0.46, [0.65, 2.3]).panes([2, 1]),
                sash(&[1.6, 4.8, 8.0, 11.2], 0.46, [3.45, 4.95]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[2.45, 5.95, 9.45], 0.46, [0.65, 2.3]).panes([2, 1]),
                sash(&[2.45, 5.95, 9.45], 0.46, [3.45, 4.95]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.8),
            &[
                sash(&[2.45, 5.95, 9.45], 0.46, [0.65, 2.3]).panes([2, 1]),
                sash(&[2.45, 5.95, 9.45], 0.46, [3.45, 4.95]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.2, -0.4, 5.8, 0.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.0, -0.4], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.2, 11.2, 8.8, 12.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.0, 12.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.3, 7.6],
        half: [0.5, 0.4],
        top: 9.9,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -0.8], [5.0, -8.7]], 1.4)],
        coolers: &[[14.2, 7.4], [14.2, 6.4]],
        trees: &[[-1292.0, 1233.0, 2.0, 6.8], [-1289.5, 1223.5, 1.5, 6.7]],
        lot: &[
            [-1276.2, 1216.8],
            [-1292.8, 1217.6],
            [-1291.9, 1245.9],
            [-1275.4, 1245.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
