//! 870 College Street: a house of 1900 with two storeys under a dark hip roof with gables, with a red brick walk.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0508"],
    address: "870 College St",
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
            what: "Dark roof, light porch roof, brick walk",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-912.2, 1071.7));

pub static HOME: Home = Home {
    at: [-915.20, 1061.68, 130.6],
    floor: 35.45,
    coat: Coat {
        wall: C(0xd5d8d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55585c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.47, 2.95, 10.56, 13.9], 7.9, 0.35, Crown::Hip(11.0)),
        Part::new([0.47, 13.9, 7.67, 18.09], 3.6, 0.35, Crown::Shed(On::Front(0.0), 5.4)),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[5.2], 0.48, [0.0, 2.15]),
                sash(&[2.15, 8.88], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(13.9),
            &[sash(&[9.12], 0.46, [0.65, 2.75]), sash(&[9.12], 0.46, [4.5, 6.45])],
        ),
        (
            On::Left(0.47),
            &[
                sash(&[4.32, 7.06, 9.79, 12.53], 0.46, [0.65, 2.75]),
                sash(&[4.32, 7.06, 9.79, 12.53], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Right(10.56),
            &[
                sash(&[4.32, 7.06, 9.79, 12.53], 0.46, [0.65, 2.75]),
                sash(&[4.32, 7.06, 9.79, 12.53], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Back(18.09),
            &[
                hole(Kind::Glazed, &[5.87], 0.45, [0.0, 2.1]),
                sash(&[2.27], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.47), &[sash(&[16.0], 0.46, [0.65, 2.75])]),
        (On::Right(7.67), &[sash(&[16.0], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.6, 10.0, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [0.9, 0.9],
                [3.83, 0.9],
                [6.77, 0.9],
                [9.7, 0.9],
                [0.9, 2.85],
                [9.7, 2.85],
            ],
            rails: &[
                &[[1.1, 0.9], [3.63, 0.9]],
                &[[6.97, 0.9], [9.5, 0.9]],
                &[[0.9, 1.1], [0.9, 2.65]],
                &[[9.7, 1.1], [9.7, 2.65]],
            ],
            steps: &[([5.2, 0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.07, 18.09, 6.67, 19.19],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.87, 19.19], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.2, -0.9], [5.2, -10.55]], 1.4)],
        shrubs: &[([7.7, -1.1], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[
            [-894.5, 1085.0, 4.0, 15.1],
            [-884.5, 1093.0, 5.0, 13.5],
            [-881.5, 1097.5, 7.0, 13.5],
            [-890.5, 1091.0, 2.0, 12.4],
            [-903.0, 1083.5, 3.0, 10.7],
        ],
        lot: &[
            [-890.3, 1082.4],
            [-918.9, 1060.9],
            [-924.1, 1071.3],
            [-882.8, 1103.0],
            [-875.8, 1093.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
