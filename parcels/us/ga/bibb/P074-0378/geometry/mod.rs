//! 1122 Linden Avenue: a house of two storeys under a hip roof with gables, with a porch in front.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0378"],
    address: "1122 Linden Ave",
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

crate::home_detail!(Vec2::new(-1343.4, 1318.5));

pub static HOME: Home = Home {
    at: [-1354.12, 1312.40, 87.1],
    floor: 31.64,
    coat: Coat {
        wall: C(0xdbdccf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x85888a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 4.5, 12.0, 15.5], 7.4, 0.35, Crown::Hip(11.6)),
        Part::new([2.1, 15.5, 12.0, 18.6], 3.6, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(4.5),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[1.5, 4.5, 7.5, 10.5], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(15.5),
            &[
                sash(&[1.0], 0.46, [0.65, 2.75]),
                sash(&[1.5, 4.5, 7.5, 10.5], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[5.88, 8.62, 11.38, 14.12], 0.46, [0.65, 2.75]),
                sash(&[5.88, 8.62, 11.38, 14.12], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Right(12.0),
            &[
                sash(&[5.88, 8.62, 11.38, 14.12], 0.46, [0.65, 2.75]),
                sash(&[5.88, 8.62, 11.38, 14.12], 0.46, [4.45, 6.4]),
            ],
        ),
        (
            On::Back(18.6),
            &[
                hole(Kind::Glazed, &[7.05], 0.45, [0.0, 2.1]),
                sash(&[3.75, 10.35], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(2.1), &[sash(&[17.05], 0.46, [0.65, 2.75])]),
        (On::Right(12.0), &[sash(&[17.05], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [1.0, 1.2, 12.0, 4.5],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [1.3, 1.5],
                [3.9, 1.5],
                [5.15, 1.5],
                [7.25, 1.5],
                [9.1, 1.5],
                [11.7, 1.5],
                [1.3, 4.4],
                [11.7, 4.4],
            ],
            rails: &[
                &[[1.5, 1.5], [3.7, 1.5]],
                &[[4.1, 1.5], [4.95, 1.5]],
                &[[7.45, 1.5], [8.9, 1.5]],
                &[[9.3, 1.5], [11.5, 1.5]],
                &[[1.3, 1.7], [1.3, 4.2]],
                &[[11.7, 1.7], [11.7, 4.2]],
            ],
            steps: &[([6.2, 1.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.25, 18.6, 7.85, 19.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.05, 19.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.6, 10.7],
        half: [0.5, 0.4],
        top: 12.9,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        trees: &[
            [-1343.0, 1309.5, 2.5, 17.0],
            [-1356.0, 1323.0, 3.0, 5.2],
            [-1355.5, 1314.0, 3.0, 4.8],
        ],
        lot: &[
            [-1326.9, 1309.1],
            [-1356.4, 1309.4],
            [-1356.3, 1324.7],
            [-1326.6, 1325.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1122",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [3.8, 4.5, 8.15, 15.5],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 4.5, 3.8, 9.87],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 9.87, 3.8, 13.45],
        }, // study
        Section {
            level: 0,
            plan: [0.0, 13.45, 3.8, 15.5],
        }, // half
        Section {
            level: 0,
            plan: [8.15, 4.5, 12.0, 9.87],
        }, // dining
        Section {
            level: 0,
            plan: [8.15, 9.87, 12.0, 15.5],
        }, // kitchen
        Section {
            level: 1,
            plan: [3.8, 4.5, 6.8, 13.3],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 4.5, 3.8, 9.31],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 9.31, 3.8, 10.69],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 10.69, 3.8, 15.5],
        }, // bed
        Section {
            level: 1,
            plan: [6.8, 4.5, 12.0, 10.0],
        }, // bed
        Section {
            level: 1,
            plan: [6.8, 10.0, 12.0, 15.5],
        }, // bed
        Section {
            level: 1,
            plan: [3.8, 13.3, 6.8, 15.5],
        }, // bath
    ],
};
