//! 1670 Lawton Avenue: a house under steep grey roofs, almost hidden by large trees.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0579"],
    address: "1670 Lawton Ave",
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
            what: "Roof under the trees: the lidar reaches only parts of it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms, 2 baths, hardwood floors and a fireplace, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1449.7, 1441.2));

pub static HOME: Home = Home {
    at: [-1444.47, 1434.47, 180.0],
    floor: 31.20,
    coat: Coat {
        wall: C(0xd6dad6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x74777a),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 2.9, 12.36, 11.4], 3.7, 0.35, Crown::Hip(8.6))],
    walls: &[
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[1.54, 4.63, 7.72, 10.81], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(11.4),
            &[
                hole(Kind::Glazed, &[7.72], 0.45, [0.0, 2.1]),
                sash(&[1.54, 4.63, 10.81], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.0), &[sash(&[4.32, 7.15, 9.98], 0.46, [0.65, 2.75])]),
        (On::Right(12.36), &[sash(&[4.32, 7.15, 9.98], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.7, 8.6, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[
                [0.3, 1.0],
                [2.97, 1.0],
                [5.15, 1.0],
                [7.25, 1.0],
                [8.3, 1.0],
                [0.3, 2.8],
                [8.3, 2.8],
            ],
            rails: &[
                &[[0.5, 1.0], [2.77, 1.0]],
                &[[3.17, 1.0], [4.95, 1.0]],
                &[[7.45, 1.0], [8.1, 1.0]],
                &[[0.3, 1.2], [0.3, 2.6]],
                &[[8.3, 1.2], [8.3, 2.6]],
            ],
            steps: &[([6.2, 0.7], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.92, 11.4, 8.53, 12.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.72, 12.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.0, 6.2],
        half: [0.5, 0.4],
        top: 9.7,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -0.8], [6.2, -3.2]], 1.4)],
        trees: &[
            [-1455.5, 1458.5, 7.0, 22.3],
            [-1458.0, 1431.0, 3.0, 10.0],
            [-1444.5, 1431.5, 3.0, 7.5],
            [-1443.5, 1437.5, 1.5, 8.3],
        ],
        lot: &[
            [-1441.2, 1430.6],
            [-1458.9, 1430.7],
            [-1458.7, 1467.4],
            [-1440.5, 1467.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1670",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.3, 2.9, 7.05, 11.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.9, 5.3, 6.17],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 6.17, 5.3, 8.78],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 8.78, 5.3, 11.4],
        }, // bed
        Section {
            level: 0,
            plan: [7.05, 2.9, 12.36, 6.43],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.05, 6.43, 12.36, 8.19],
        }, // bath
        Section {
            level: 0,
            plan: [7.05, 8.19, 12.36, 11.4],
        }, // bed
    ],
};
