//! 1585 Lawton Avenue: a low house with several gables under large trees.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0382"],
    address: "1585 Lawton Ave",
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
            what: "Eaves: the lidar reaches the roof only at its edges",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Ridges, chimney top and the shape of the roof under the trees",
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

crate::home_detail!(Vec2::new(-1348.0, 1399.4));

pub static HOME: Home = Home {
    at: [-1355.63, 1407.17, -2.2],
    floor: 34.17,
    coat: Coat {
        wall: C(0xe0d8c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8b8477),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([4.16, 3.0, 12.27, 14.2], 3.4, 0.35, Crown::Hip(6.9)),
        Part::new([1.78, 3.0, 4.16, 9.4], 3.4, 0.35, Crown::Hip(4.8)),
        Part::new([4.9, 14.2, 12.27, 17.2], 3.1, 0.35, Crown::Hip(4.6)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15]),
                sash(&[5.51, 10.92], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(4.16), &[sash(&[10.6, 13.0], 0.46, [0.65, 2.75])]),
        (On::Right(12.27), &[sash(&[4.4, 7.2, 10.0, 12.8], 0.46, [0.65, 2.75])]),
        (On::Front(3.0), &[sash(&[2.97], 0.46, [0.65, 2.75])]),
        (On::Back(9.4), &[sash(&[2.97], 0.46, [0.65, 2.75])]),
        (On::Left(1.78), &[sash(&[4.6, 7.8], 0.46, [0.65, 2.75])]),
        (
            On::Back(17.2),
            &[
                hole(Kind::Glazed, &[10.43], 0.45, [0.0, 2.1]),
                sash(&[6.74], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(4.9), &[sash(&[15.7], 0.46, [0.65, 2.55])]),
        (On::Right(12.27), &[sash(&[15.7], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [4.16, 0.9, 12.27, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [4.46, 1.2],
                [6.35, 1.2],
                [8.45, 1.2],
                [9.47, 1.2],
                [11.97, 1.2],
                [4.46, 2.9],
                [11.97, 2.9],
            ],
            rails: &[
                &[[4.66, 1.2], [6.15, 1.2]],
                &[[8.65, 1.2], [9.27, 1.2]],
                &[[9.67, 1.2], [11.77, 1.2]],
                &[[4.46, 1.4], [4.46, 2.7]],
                &[[11.97, 1.4], [11.97, 2.7]],
            ],
            steps: &[([7.4, 0.9], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.63, 17.2, 11.23, 18.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.43, 18.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.2, 3.9],
        half: [0.5, 0.4],
        top: 6.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.4, -0.6], [7.4, -7.25]], 1.4)],
        trees: &[
            [-1343.0, 1385.0, 2.5, 18.3],
            [-1342.5, 1388.5, 2.5, 17.5],
            [-1354.0, 1383.5, 6.5, 14.9],
        ],
        lot: &[
            [-1342.0, 1374.1],
            [-1355.9, 1374.2],
            [-1355.6, 1401.9],
            [-1340.5, 1401.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
