//! 1606 Lawton Avenue: a house of two storeys under a tall hip roof with gables, restored in 2013.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0575"],
    address: "1606 Lawton Ave",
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
            what: "The rooms: a listing tells of 4 bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1379.2, 1442.2));

pub static HOME: Home = Home {
    at: [-1372.67, 1433.15, 179.6],
    floor: 33.13,
    coat: Coat {
        wall: C(0xdfe1da),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x808488),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.0, 12.73, 14.2], 7.6, 0.35, Crown::Hip(10.9)),
        Part::new([0.77, 14.2, 12.73, 16.6], 3.6, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.0),
            &[
                hole(Kind::Glazed, &[5.5], 0.48, [0.0, 2.15]),
                sash(&[1.59, 7.96, 11.14], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(14.2), &[sash(&[1.59, 4.77, 7.96, 11.14], 0.46, [4.5, 6.45])]),
        (
            On::Left(0.0),
            &[
                sash(&[2.65, 5.95, 9.25, 12.55], 0.46, [0.65, 2.75]),
                sash(&[2.65, 5.95, 9.25, 12.55], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Right(12.73),
            &[
                sash(&[2.65, 5.95, 9.25, 12.55], 0.46, [0.65, 2.75]),
                sash(&[2.65, 5.95, 9.25, 12.55], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Back(16.6),
            &[
                hole(Kind::Glazed, &[8.25], 0.45, [0.0, 2.1]),
                sash(&[2.27, 5.26, 11.23], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.77), &[sash(&[15.4], 0.46, [0.65, 2.75])]),
        (On::Right(12.73), &[sash(&[15.4], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, -1.4, 12.73, 1.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.3, -1.1],
                [3.33, -1.1],
                [4.45, -1.1],
                [6.55, -1.1],
                [9.4, -1.1],
                [12.43, -1.1],
                [0.3, 0.9],
                [12.43, 0.9],
            ],
            rails: &[
                &[[0.5, -1.1], [3.13, -1.1]],
                &[[3.53, -1.1], [4.25, -1.1]],
                &[[6.75, -1.1], [9.2, -1.1]],
                &[[9.6, -1.1], [12.23, -1.1]],
                &[[0.3, -0.9], [0.3, 0.7]],
                &[[12.43, -0.9], [12.43, 0.7]],
            ],
            steps: &[([5.5, -1.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.45, 16.6, 9.05, 17.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.25, 17.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.3, 3.4],
        half: [0.5, 0.4],
        top: 12.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        trees: &[
            [-1386.0, 1460.5, 5.0, 23.2],
            [-1378.0, 1462.0, 2.0, 17.3],
            [-1388.0, 1432.5, 2.5, 7.7],
        ],
        lot: &[
            [-1371.7, 1430.2],
            [-1388.9, 1430.3],
            [-1388.8, 1467.1],
            [-1371.3, 1467.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1606",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.3, 1.0, 6.7, 14.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 1.0, 4.3, 8.11],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 8.11, 4.3, 14.2],
        }, // study
        Section {
            level: 0,
            plan: [6.7, 1.0, 12.73, 6.96],
        }, // living
        Section {
            level: 0,
            plan: [6.7, 6.96, 12.73, 11.9],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.7, 11.9, 12.73, 14.2],
        }, // half
        Section {
            level: 1,
            plan: [4.1, 1.0, 6.7, 12.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 1.0, 4.1, 7.6],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 7.6, 4.1, 14.2],
        }, // bed
        Section {
            level: 1,
            plan: [6.7, 1.0, 12.73, 6.63],
        }, // bed
        Section {
            level: 1,
            plan: [6.7, 6.63, 12.73, 8.57],
        }, // bath
        Section {
            level: 1,
            plan: [6.7, 8.57, 12.73, 14.2],
        }, // bed
        Section {
            level: 1,
            plan: [4.1, 12.0, 6.7, 14.2],
        }, // bath
    ],
};
