//! 1245 Linden Avenue: a low tan house of 1900 under a red-brown roof, with a round arch in its big front gable and a porch round three sides.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0573"],
    address: "1245 Linden Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tan boards, dark red base and trim, front gable over a round arch, porch with turned posts and spindle rail, wide steps with walls beside them, dark double door between lanterns, walk, lawn and shrubs",
            known: Known::Seen,
            from: "Photo of a sales listing, looked at only",
        },
        Evidence {
            what: "Carved wood mantels, beadboard panelling, built-in bookcases, a claw-foot tub, an arched hall and wood floors",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1382.4, 1492.5));

pub static HOME: Home = Home {
    at: [-1373.49, 1499.36, -90.5],
    floor: 34.91,
    coat: Coat {
        wall: C(0xc9b896),
        boards: Some(0.14),
        base: C(0x6c2830),
        trim: C(0xd8caa8),
        shutter: C(0x2a302e),
        roof: C(0x7c4a40),
        door: C(0x1d2430),
    },
    parts: &[
        Part::new([2.4, 3.0, 11.4, 19.6], 3.7, 0.35, Crown::Hip(7.4)),
        Part::new([4.3, 0.1, 9.5, 8.0], 3.7, 0.35, Crown::Deep(6.7)).on(2.82),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15]),
                sash(&[3.9, 9.9], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(19.6),
            &[
                hole(Kind::Glazed, &[6.9], 0.45, [0.0, 2.1]),
                sash(&[3.9, 9.9], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(2.4),
            &[sash(&[4.66, 7.98, 11.3, 14.62, 17.94], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(11.4),
            &[sash(&[4.66, 7.98, 11.3, 14.62, 17.94], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.89, 0.2, 12.98, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [1.19, 0.5],
                [4.06, 0.5],
                [5.85, 0.5],
                [7.95, 0.5],
                [9.81, 0.5],
                [12.68, 0.5],
                [1.19, 2.9],
                [12.68, 2.9],
            ],
            rails: &[
                &[[1.39, 0.5], [3.86, 0.5]],
                &[[4.26, 0.5], [5.65, 0.5]],
                &[[8.15, 0.5], [9.61, 0.5]],
                &[[10.01, 0.5], [12.48, 0.5]],
                &[[1.19, 0.7], [1.19, 2.7]],
                &[[12.68, 0.7], [12.68, 2.7]],
            ],
            steps: &[([6.9, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.89, 3.0, 2.4, 9.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[1.19, 3.3], [1.19, 6.1], [1.19, 8.9], [2.1, 8.7]],
            rails: &[
                &[[1.19, 3.5], [1.19, 5.9]],
                &[[1.19, 6.3], [1.19, 8.7]],
                &[[1.39, 8.7], [1.9, 8.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.4, 3.0, 12.98, 9.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[12.68, 3.3], [12.68, 6.1], [12.68, 8.9], [11.7, 8.7]],
            rails: &[
                &[[12.68, 3.5], [12.68, 5.9]],
                &[[12.68, 6.3], [12.68, 8.7]],
                &[[11.9, 8.7], [12.48, 8.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.1, 19.6, 7.7, 20.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.9, 20.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.9, -1.3], [6.9, -4.7]], 1.4)],
        shrubs: &[([3.3, -1.1], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[
            [-1408.5, 1497.5, 6.5, 12.8],
            [-1402.0, 1489.5, 4.0, 11.3],
            [-1397.5, 1495.5, 3.0, 4.7],
        ],
        lot: &[
            [-1371.5, 1486.2],
            [-1421.9, 1486.1],
            [-1421.8, 1500.7],
            [-1371.3, 1501.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1245",
    storeys: &[[0.0, 2.79]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.95, 3.0, 7.85, 19.6],
        }, // hall
        Section {
            level: 0,
            plan: [2.4, 3.0, 5.95, 8.66],
        }, // living
        Section {
            level: 0,
            plan: [2.4, 8.66, 5.95, 12.83],
        }, // bed
        Section {
            level: 0,
            plan: [2.4, 12.83, 5.95, 15.28],
        }, // bath
        Section {
            level: 0,
            plan: [2.4, 15.28, 5.95, 19.6],
        }, // bed
        Section {
            level: 0,
            plan: [7.85, 3.0, 11.4, 7.31],
        }, // dining
        Section {
            level: 0,
            plan: [7.85, 7.31, 11.4, 12.65],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.85, 12.65, 11.4, 15.31],
        }, // bath
        Section {
            level: 0,
            plan: [7.85, 15.31, 11.4, 19.6],
        }, // bed
    ],
};
