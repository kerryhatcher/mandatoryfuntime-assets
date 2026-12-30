//! 931 College Street: a house of 1900 with two storeys under a dark hip roof.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0487"],
    address: "931 College St",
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

crate::home_detail!(Vec2::new(-1024.1, 1095.3));

pub static HOME: Home = Home {
    at: [-1017.39, 1099.76, -92.8],
    floor: 31.94,
    coat: Coat {
        wall: C(0xd9d6ca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55595d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.23, 1.95, 11.71, 13.27], 7.0, 0.35, Crown::Hip(10.6)),
        Part::new([0.1, 13.27, 7.72, 15.67], 6.4, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.95),
            &[
                hole(Kind::Glazed, &[6.0], 0.48, [0.0, 2.15]),
                sash(&[1.67, 4.54, 7.41, 10.28], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(13.27),
            &[sash(&[9.67], 0.46, [0.65, 2.75]), sash(&[9.67], 0.46, [4.25, 6.2])],
        ),
        (
            On::Left(0.23),
            &[
                sash(&[3.37, 6.2, 9.03, 11.86], 0.46, [0.65, 2.75]),
                sash(&[3.37, 6.2, 9.03, 11.86], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(11.71),
            &[
                sash(&[3.37, 6.2, 9.03, 11.86], 0.46, [0.65, 2.75]),
                sash(&[3.37, 6.2, 9.03, 11.86], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(15.67),
            &[
                hole(Kind::Glazed, &[5.81], 0.45, [0.0, 2.1]),
                sash(&[2.0], 0.46, [0.65, 2.55]),
                sash(&[2.0, 5.81], 0.46, [3.95, 5.7]),
            ],
        ),
        (
            On::Left(0.1),
            &[sash(&[14.47], 0.46, [0.65, 2.55]), sash(&[14.47], 0.46, [3.95, 5.7])],
        ),
        (
            On::Right(7.72),
            &[sash(&[14.47], 0.46, [0.65, 2.55]), sash(&[14.47], 0.46, [3.95, 5.7])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.23, -0.3, 11.71, 1.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.53, 0.0],
                [3.25, 0.0],
                [4.95, 0.0],
                [7.05, 0.0],
                [8.69, 0.0],
                [11.41, 0.0],
                [0.53, 1.85],
                [11.41, 1.85],
            ],
            rails: &[
                &[[0.73, 0.0], [3.05, 0.0]],
                &[[3.45, 0.0], [4.75, 0.0]],
                &[[7.25, 0.0], [8.49, 0.0]],
                &[[8.89, 0.0], [11.21, 0.0]],
                &[[0.53, 0.2], [0.53, 1.65]],
                &[[11.41, 0.2], [11.41, 1.65]],
            ],
            steps: &[([6.0, -0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.01, 15.67, 6.61, 16.77],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.81, 16.77], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.0, -1.8], [6.0, -7.2]], 1.4)],
        trees: &[[-1021.5, 1086.5, 2.0, 18.0], [-1036.5, 1087.5, 2.5, 9.4]],
        lot: &[
            [-1013.2, 1084.5],
            [-1049.2, 1085.4],
            [-1049.2, 1100.7],
            [-1012.6, 1100.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
