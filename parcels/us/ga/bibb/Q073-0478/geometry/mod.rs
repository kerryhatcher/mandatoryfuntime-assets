//! 1095 College Street: a Queen Anne house of about 1888 under a steep brown roof with gables, at the roundabout of College and Oglethorpe Streets.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0478"],
    address: "1095 College St",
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
            what: "Brown roof with gables and brick chimneys, the rounded front of the porch, the drive and white wall",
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
    also: &[Vec2::new(-1047.7, 1223.2)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1027.9, 1237.1));

pub static HOME: Home = Home {
    at: [-1018.95, 1243.35, -90.8],
    floor: 35.21,
    coat: Coat {
        wall: C(0xdccfae),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a5c48),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.17, 3.0, 12.26, 13.45], 7.0, 0.35, Crown::Hip(11.6)).brackets(),
        Part::new([1.17, 13.45, 12.26, 18.91], 3.7, 0.35, Crown::Shed(On::Front(0.0), 5.6)),
        Part::new([14.66, 26.76, 26.75, 31.95], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([6.8, 2.6, 11.4, 9.0], 7.05, 0.35, Crown::Deep(10.6)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[2.56], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Front(2.6), &[sash(&[8.1, 10.79], 0.46, [0.65, 2.75])]),
        (
            On::Left(1.17),
            &[
                sash(&[4.74, 8.22, 11.71], 0.46, [0.65, 2.75]),
                sash(&[4.74, 8.22, 11.71], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(12.26),
            &[
                sash(&[4.74, 8.22, 11.71], 0.46, [0.65, 2.75]),
                sash(&[4.74, 8.22, 11.71], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(18.91),
            &[
                hole(Kind::Glazed, &[8.1], 0.45, [0.0, 2.1]),
                sash(&[2.56, 5.33, 10.87], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(1.17), &[sash(&[14.81, 17.55], 0.46, [0.65, 2.75])]),
        (On::Right(12.26), &[sash(&[14.81, 17.55], 0.46, [0.65, 2.75])]),
        (
            On::Front(26.76),
            &[
                hole(Kind::Garage, &[16.68], 1.25, [-0.75, 1.4]),
                hole(Kind::Garage, &[20.7], 1.25, [-0.75, 1.4]),
                hole(Kind::Garage, &[24.73], 1.25, [-0.75, 1.4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.17, 0.4, 12.26, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Turned(0.1),
            posts: &[
                [1.47, 0.7],
                [3.95, 0.7],
                [6.05, 0.7],
                [6.71, 0.7],
                [9.34, 0.7],
                [11.96, 0.7],
                [1.47, 2.9],
                [11.96, 2.9],
            ],
            rails: &[
                &[[1.67, 0.7], [3.75, 0.7]],
                &[[6.91, 0.7], [9.14, 0.7]],
                &[[9.54, 0.7], [11.76, 0.7]],
                &[[1.47, 0.9], [1.47, 2.7]],
                &[[11.96, 0.9], [11.96, 2.7]],
            ],
            steps: &[([5.0, 0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.3, 18.91, 8.9, 20.01],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.1, 20.01], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [11.3, 8.5],
            half: [0.5, 0.4],
            top: 13.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.4, 9.6],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -1.1], [5.0, -11.0]], 1.4)],
        walls: &[(&[[12.8, 32.8], [-0.2, 33.0]], 0.3, 0.6, Mat::Concrete)],
        trees: &[
            [-1052.0, 1228.1, 3.4, 10.7],
            [-1051.5, 1243.5, 2.0, 3.2],
            [-1052.0, 1239.0, 2.0, 3.1],
        ],
        lot: &[
            [-1047.9, 1212.6],
            [-1053.8, 1212.6],
            [-1053.7, 1245.5],
            [-1015.4, 1245.0],
            [-1015.5, 1229.6],
            [-1047.5, 1229.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
