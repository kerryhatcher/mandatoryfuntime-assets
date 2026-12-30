//! 1609 Lawton Avenue: a house of two storeys under a hip roof, with a porch round its right corner and a deck behind.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0436"],
    address: "1609 Lawton Ave",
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
            what: "The rooms: a listing tells of 3 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1380.0, 1401.2));

pub static HOME: Home = Home {
    at: [-1386.69, 1410.77, -0.9],
    floor: 32.71,
    coat: Coat {
        wall: C(0xd3dadb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x74777b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.92, 2.86, 10.1, 14.0], 7.1, 0.35, Crown::Hip(10.6)),
        Part::new([0.92, 14.0, 10.1, 19.7], 3.6, 0.35, Crown::Hip(5.6)),
    ],
    walls: &[
        (
            On::Front(2.86),
            &[
                hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15]),
                sash(&[5.51, 8.57], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(14.0), &[sash(&[2.45, 5.51, 8.57], 0.46, [4.3, 6.25])]),
        (
            On::Left(0.92),
            &[
                sash(&[4.25, 7.04, 9.82, 12.61], 0.46, [0.65, 2.75]),
                sash(&[4.25, 7.04, 9.82, 12.61], 0.46, [4.3, 6.25]),
            ],
        ),
        (
            On::Right(10.1),
            &[
                sash(&[4.25, 7.04, 9.82, 12.61], 0.46, [0.65, 2.75]),
                sash(&[10.29, 12.77], 0.46, [4.3, 6.25]),
            ],
        ),
        (
            On::Back(19.7),
            &[
                hole(Kind::Glazed, &[5.51], 0.45, [0.0, 2.1]),
                sash(&[2.45, 8.57], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.92), &[sash(&[15.43, 18.27], 0.46, [0.65, 2.75])]),
        (On::Right(10.1), &[sash(&[15.43, 18.27], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.92, 0.6, 13.2, 2.86],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [1.22, 0.9],
                [4.14, 0.9],
                [7.06, 0.9],
                [9.98, 0.9],
                [12.9, 0.9],
                [1.22, 2.76],
                [12.9, 2.76],
            ],
            rails: &[
                &[[4.34, 0.9], [6.86, 0.9]],
                &[[7.26, 0.9], [9.78, 0.9]],
                &[[10.18, 0.9], [12.7, 0.9]],
                &[[1.22, 1.1], [1.22, 2.56]],
                &[[12.9, 1.1], [12.9, 2.56]],
            ],
            steps: &[([3.0, 0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.1, 2.86, 13.2, 9.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[12.9, 3.16], [12.9, 6.13], [12.9, 9.1], [10.4, 8.9]],
            rails: &[
                &[[12.9, 3.36], [12.9, 5.93]],
                &[[12.9, 6.33], [12.9, 8.9]],
                &[[10.6, 8.9], [12.7, 8.9]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.71, 19.7, 6.31, 20.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.51, 20.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.9, 8.2],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, -0.9], [3.0, -4.3]], 1.4)],
        coolers: &[[10.9, 20.2]],
        trees: &[[-1377.0, 1376.5, 3.0, 3.7]],
        lot: &[
            [-1372.5, 1375.0],
            [-1388.8, 1375.0],
            [-1388.3, 1411.7],
            [-1372.2, 1411.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1609",
    storeys: &[[0.0, 3.5], [3.85, 6.55]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.92, 2.86, 3.75, 14.0],
        }, // hall
        Section {
            level: 0,
            plan: [3.75, 2.86, 10.1, 7.71],
        }, // living
        Section {
            level: 0,
            plan: [3.75, 7.71, 10.1, 10.87],
        }, // dining
        Section {
            level: 0,
            plan: [3.75, 10.87, 10.1, 14.0],
        }, // study
        Section {
            level: 0,
            plan: [3.22, 14.0, 10.1, 19.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.92, 14.0, 3.22, 19.7],
        }, // laundry
        Section {
            level: 1,
            plan: [0.92, 2.86, 3.75, 11.8],
        }, // landing
        Section {
            level: 1,
            plan: [3.75, 2.86, 10.1, 6.0],
        }, // bed
        Section {
            level: 1,
            plan: [3.75, 6.0, 10.1, 9.14],
        }, // bed
        Section {
            level: 1,
            plan: [3.75, 9.14, 10.1, 12.07],
        }, // bed
        Section {
            level: 1,
            plan: [3.75, 12.07, 10.1, 14.0],
        }, // bath
        Section {
            level: 1,
            plan: [0.92, 11.8, 3.75, 14.0],
        }, // bath
    ],
};
