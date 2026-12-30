//! 511 Monroe St: a small house of about 1880 with a grey roof on a wooded lot.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0223"],
    address: "511 Monroe St",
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

crate::home_detail!(Vec2::new(-1259.8, 584.7));

pub static HOME: Home = Home {
    at: [-1251.97, 585.87, -104.5],
    floor: 21.44,
    coat: Coat {
        wall: C(0xdedacd),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x777a7e),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 0.0, 8.4, 16.0], 3.0, 0.35, Crown::Hip(5.6))],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[4.2], 0.48, [0.0, 2.15]),
                sash(&[1.4, 7.0], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(16.0),
            &[
                hole(Kind::Glazed, &[4.2], 0.45, [0.0, 2.1]),
                sash(&[1.4, 7.0], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[1.6, 4.8, 8.0, 11.2, 14.4], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (
            On::Right(8.4),
            &[sash(&[1.6, 4.8, 8.0, 11.2, 14.4], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.4, -1.1, 5.0, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.2, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.4, 16.0, 5.0, 17.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.2, 17.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.2, -1.5], [4.2, -15.4]], 1.4)],
        trees: &[
            [-1275.5, 608.5, 7.0, 16.2],
            [-1276.5, 603.5, 7.0, 15.8],
            [-1281.5, 604.0, 2.0, 16.0],
            [-1275.5, 590.5, 7.0, 17.5],
            [-1270.5, 588.0, 5.0, 14.2],
            [-1268.0, 592.0, 3.0, 13.6],
            [-1278.0, 581.0, 7.0, 11.8],
            [-1251.5, 577.0, 4.5, 9.9],
            [-1294.0, 584.5, 3.0, 3.3],
        ],
        lot: &[
            [-1249.6, 567.7],
            [-1296.3, 579.8],
            [-1288.2, 612.0],
            [-1272.5, 608.1],
            [-1275.4, 596.0],
            [-1244.0, 588.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
