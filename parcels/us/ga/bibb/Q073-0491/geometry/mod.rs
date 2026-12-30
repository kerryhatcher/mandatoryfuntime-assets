//! 1040 College Street: a large house of 1900 with two storeys under a grey roof with gables, with a drive at its left.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0491"],
    address: "1040 College St",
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
            what: "Grey roof, asphalt drive, walk, steps behind",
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

crate::home_detail!(Vec2::new(-968.9, 1175.7));

pub static HOME: Home = Home {
    at: [-982.06, 1168.54, 89.5],
    floor: 34.10,
    coat: Coat {
        wall: C(0xdfdbcc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8d90),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.65, 3.0, 11.0, 17.58], 6.8, 0.35, Crown::Hip(10.6)),
        Part::new([11.0, 2.63, 13.32, 13.25], 6.8, 0.35, Crown::Hip(8.6)),
        Part::new([1.81, 17.58, 11.01, 25.04], 3.2, 0.35, Crown::Hip(5.2)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15]),
                sash(&[2.38, 9.28], 0.46, [0.65, 2.55]),
                sash(&[2.38, 5.83, 9.28], 0.46, [4.15, 5.9]),
            ],
        ),
        (On::Back(17.58), &[sash(&[2.38, 5.83, 9.28], 0.46, [4.15, 5.9])]),
        (
            On::Left(0.65),
            &[
                sash(&[4.46, 7.37, 10.29, 13.21, 16.12], 0.46, [0.65, 2.55]),
                sash(&[4.46, 7.37, 10.29, 13.21, 16.12], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Right(11.0),
            &[sash(&[15.39], 0.46, [0.65, 2.55]), sash(&[15.39], 0.46, [4.15, 5.9])],
        ),
        (On::Front(2.63), &[sash(&[12.16], 0.46, [0.65, 2.55])]),
        (
            On::Back(13.25),
            &[sash(&[12.16], 0.46, [0.65, 2.55]), sash(&[12.16], 0.46, [4.15, 5.9])],
        ),
        (
            On::Right(13.32),
            &[
                sash(&[4.4, 7.94, 11.48], 0.46, [0.65, 2.55]),
                sash(&[4.4, 7.94, 11.48], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Back(25.04),
            &[
                hole(Kind::Glazed, &[6.41], 0.45, [0.0, 2.1]),
                sash(&[3.34, 9.48], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(1.81), &[sash(&[19.45, 23.17], 0.46, [0.65, 2.55])]),
        (On::Right(11.01), &[sash(&[19.45, 23.17], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.65, 0.1, 12.24, 2.63],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[
                [0.95, 0.4],
                [3.7, 0.4],
                [5.85, 0.4],
                [7.95, 0.4],
                [9.19, 0.4],
                [11.94, 0.4],
                [0.95, 2.53],
                [11.94, 2.53],
                [3.7, 2.33],
                [6.44, 2.33],
                [9.19, 2.33],
            ],
            rails: &[
                &[[1.15, 0.4], [3.5, 0.4]],
                &[[3.9, 0.4], [5.65, 0.4]],
                &[[8.15, 0.4], [8.99, 0.4]],
                &[[9.39, 0.4], [11.74, 0.4]],
                &[[0.95, 0.6], [0.95, 2.33]],
                &[[11.94, 0.6], [11.94, 2.33]],
                &[[1.15, 2.33], [3.5, 2.33]],
                &[[3.9, 2.33], [6.24, 2.33]],
                &[[6.64, 2.33], [8.99, 2.33]],
                &[[9.39, 2.33], [11.74, 2.33]],
            ],
            steps: &[([6.9, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.61, 25.04, 7.21, 26.14],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.41, 26.14], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.2, 8.2],
        half: [0.5, 0.4],
        top: 11.8,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[-4.4, -7.0], [-1.2, -7.0], [-1.2, 24.0], [-4.4, 24.0]])],
        paths: &[(Mat::Concrete, &[[6.9, -1.4], [6.9, -11.8]], 1.4)],
        trees: &[[-940.0, 1180.0, 1.5, 13.0], [-935.5, 1181.0, 1.5, 13.2]],
        lot: &[[-932.3, 1165.7], [-982.9, 1166.5], [-982.5, 1184.7], [-932.1, 1183.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
