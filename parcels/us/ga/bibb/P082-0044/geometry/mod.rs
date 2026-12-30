//! 1286 Linden Avenue: a low salmon-pink house of the early 1900s with a gable at its front left and a porch round one corner.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0044"],
    address: "1286 Linden Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Salmon-pink boards, white trim, gable with a louvred vent, porch with white square columns and no rail, red screen door between lanterns, four windows, walk and step between brick blocks, beds with shrubs, hedge",
            known: Known::Seen,
            from: "Photos of a sales listing, looked at only",
        },
        Evidence {
            what: "A long central hall, five-panel doors, a tall oak mantel with a mirror and high ceilings",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show the hall and a bedroom, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1345.0, 1523.9));

pub static HOME: Home = Home {
    at: [-1354.17, 1518.49, 89.9],
    floor: 34.75,
    coat: Coat {
        wall: C(0xe0896f),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf6f4ee),
        shutter: C(0x2a302e),
        roof: C(0x7f8285),
        door: C(0x8a2f28),
    },
    parts: &[
        Part::new([0.25, 2.6, 10.6, 19.0], 3.3, 0.35, Crown::Hip(5.9)),
        Part::new([0.6, 2.5, 4.6, 8.0], 3.4, 0.3, Crown::Deep(5.9)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[1.97, 8.88], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(19.0),
            &[
                hole(Kind::Glazed, &[5.42], 0.45, [0.0, 2.1]),
                sash(&[1.97, 8.88], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.25),
            &[sash(&[4.24, 7.52, 10.8, 14.08, 17.36], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(10.6),
            &[sash(&[4.24, 7.45, 10.8, 14.08, 17.36], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.25, 0.2, 12.19, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.55, 0.5],
                [3.38, 0.5],
                [4.35, 0.5],
                [6.45, 0.5],
                [9.06, 0.5],
                [11.89, 0.5],
                [0.55, 2.5],
                [11.89, 2.5],
            ],
            steps: &[([5.4, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.6, 2.6, 12.19, 9.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[11.89, 2.9], [11.89, 5.9], [11.89, 8.9], [10.9, 8.7]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.62, 19.0, 6.22, 20.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.42, 20.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.0, 8.2],
        half: [0.5, 0.4],
        top: 6.8,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[0.2, -3.0], [4.4, -3.0], [4.4, -0.4], [0.2, -0.4]],
            &[[6.4, -3.0], [12.0, -3.0], [12.0, -0.4], [6.4, -0.4]],
        ],
        shrubs: &[
            ([0.8, -1.2], 0.7, 1.4, Mat::DarkLeaf),
            ([3.0, -1.0], 0.6, 1.0, Mat::DarkLeaf),
            ([9.4, -1.4], 0.5, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [-1322.5, 1526.0, 7.0, 26.7],
            [-1322.5, 1521.0, 5.5, 22.1],
            [-1335.0, 1515.5, 2.0, 3.9],
        ],
        lot: &[
            [-1320.6, 1515.3],
            [-1353.7, 1515.3],
            [-1353.6, 1532.5],
            [-1320.3, 1532.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1286",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.45, 2.6, 6.35, 19.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.25, 2.6, 4.45, 6.85],
        }, // dining
        Section {
            level: 0,
            plan: [0.25, 6.85, 4.45, 12.13],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.25, 12.13, 4.45, 14.77],
        }, // bath
        Section {
            level: 0,
            plan: [0.25, 14.77, 4.45, 19.0],
        }, // bed
        Section {
            level: 0,
            plan: [6.35, 2.6, 10.6, 7.99],
        }, // living
        Section {
            level: 0,
            plan: [6.35, 7.99, 10.6, 12.31],
        }, // bed
        Section {
            level: 0,
            plan: [6.35, 12.31, 10.6, 14.73],
        }, // bath
        Section {
            level: 0,
            plan: [6.35, 14.73, 10.6, 19.0],
        }, // bed
    ],
};
