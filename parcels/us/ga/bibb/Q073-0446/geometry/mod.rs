//! 811 Tatnall St: two low houses of 1941 side by side under old trees on a back lot, behind the other frontages.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0446"],
    address: "811 Tatnall St",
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
    also: &[Vec2::new(-1165.2, 969.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1165.3, 957.9));

pub static HOME: Home = Home {
    at: [-1159.86, 961.94, -92.8],
    floor: 24.67,
    coat: Coat {
        wall: C(0xd9d4c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x6c675f),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 0.0, 8.8, 13.0], 2.8, 0.35, Crown::Deep(4.5)),
        Part::new([-11.1, 0.5, -2.9, 12.0], 2.8, 0.35, Crown::Deep(4.4)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[4.6], 0.48, [0.0, 2.15]),
                sash(&[1.88, 7.42], 0.46, [0.65, 2.45]),
            ],
        ),
        (
            On::Back(13.0),
            &[
                hole(Kind::Glazed, &[4.65], 0.45, [0.0, 2.1]),
                sash(&[1.88, 7.42], 0.46, [0.65, 2.45]),
            ],
        ),
        (On::Left(0.5), &[sash(&[1.62, 4.88, 8.12, 11.38], 0.46, [0.65, 2.45])]),
        (On::Right(8.8), &[sash(&[1.62, 4.88, 8.12, 11.38], 0.46, [0.65, 2.45])]),
        (On::Front(0.5), &[sash(&[-9.73, -4.27], 0.46, [0.65, 2.45])]),
        (On::Back(12.0), &[sash(&[-9.73, -7.0, -4.27], 0.46, [0.65, 2.45])]),
        (On::Left(-11.1), &[sash(&[1.94, 4.81, 7.69, 10.56], 0.46, [0.65, 2.45])]),
        (On::Right(-2.9), &[sash(&[1.94, 4.81, 7.69, 10.56], 0.46, [0.65, 2.45])]),
        (On::Front(0.5), &[hole(Kind::Glazed, &[-7.0], 0.45, [0.0, 2.1])]),
    ],
    porches: &[
        Porch {
            deck: [3.8, -1.1, 5.4, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.6, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.85, 13.0, 5.45, 14.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.65, 14.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-7.8, -0.6, -6.2, 0.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([-7.0, -0.6], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.6, -1.5], [4.6, -31.89]], 1.4)],
        trees: &[
            [-1156.6, 958.5, 5.9, 18.4],
            [-1152.0, 955.6, 7.0, 18.3],
            [-1136.0, 960.5, 7.0, 16.0],
            [-1142.5, 958.5, 7.0, 15.6],
            [-1162.5, 976.0, 4.0, 11.5],
        ],
        lot: &[
            [-1130.0, 959.2],
            [-1178.4, 947.9],
            [-1172.0, 976.2],
            [-1154.4, 979.4],
            [-1157.0, 969.4],
            [-1127.6, 966.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
