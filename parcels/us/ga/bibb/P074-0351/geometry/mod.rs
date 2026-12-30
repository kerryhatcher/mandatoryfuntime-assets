//! 1569 Oglethorpe St: a house of 1911 between two great round trees, with a hip roof and a small gable to the street.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0351"],
    address: "1569 Oglethorpe St",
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

crate::home_detail!(Vec2::new(-1333.9, 1235.0));

pub static HOME: Home = Home {
    at: [-1341.02, 1241.70, -0.5],
    floor: 28.19,
    coat: Coat {
        wall: C(0xe0ddd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a7d80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 0.75, 12.75, 12.3], 4.6, 0.35, Crown::Hip(7.4)),
        Part::new([4.2, 0.7, 9.0, 7.0], 4.6, 0.35, Crown::Deep(6.9)).on(4.2),
    ],
    walls: &[
        (
            On::Front(0.75),
            &[
                hole(Kind::Glazed, &[6.7], 0.48, [0.0, 2.15]),
                sash(&[2.12, 5.16, 8.19, 11.23], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(12.3),
            &[
                hole(Kind::Glazed, &[8.19], 0.45, [0.0, 2.1]),
                sash(&[2.12, 5.16, 11.23], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.6), &[sash(&[2.19, 5.08, 7.97, 10.86], 0.46, [0.65, 2.75])]),
        (
            On::Right(12.75),
            &[sash(&[2.19, 5.08, 7.97, 10.86], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.9, -0.35, 7.5, 0.75],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.7, -0.35], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.39, 12.3, 8.99, 13.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.19, 13.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.7, -0.75], [6.7, -11.15]], 1.4)],
        trees: &[
            [-1338.5, 1223.5, 3.5, 19.0],
            [-1331.0, 1215.0, 3.0, 18.4],
            [-1331.5, 1219.5, 3.5, 17.8],
            [-1338.0, 1219.0, 7.0, 17.8],
            [-1332.0, 1206.0, 7.0, 14.3],
        ],
        lot: &[
            [-1324.9, 1205.1],
            [-1340.5, 1205.4],
            [-1340.6, 1247.2],
            [-1324.2, 1246.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
