//! 1580 Lawton Avenue: a restored house of 1890 with two storeys, a gable over its left bay, a porch round its right corner, and a garage with a flat over it behind.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0589"],
    address: "1580 Lawton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, dark window frames, red door with its number above, porch with round columns, rail and small gable, brick steps, shrubs, pavilion and brick patio, garage with small and large windows, wooden fence",
            known: Known::Seen,
            from: "Photos of a sales listing of 2024 and of a packet of the planning commission of 2025, looked at only",
        },
        Evidence {
            what: "test",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1343.7, 1465.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1348.6, 1442.8));

pub static HOME: Home = Home {
    at: [-1342.24, 1433.00, 177.8],
    floor: 34.21,
    coat: Coat {
        wall: C(0xcdc4b4),
        boards: Some(0.14),
        base: C(0x8e4434),
        trim: C(0xf3f1ea),
        shutter: C(0x2a302e),
        roof: C(0x5b5c5e),
        door: C(0xb0341f),
    },
    parts: &[
        Part::new([2.22, 2.95, 10.7, 14.2], 7.2, 0.35, Crown::Hip(10.6)),
        Part::new([2.22, 14.2, 11.3, 18.8], 3.6, 0.35, Crown::Hip(5.6)),
        Part::new([0.28, 29.2, 8.75, 37.1], 4.6, 0.35, Crown::Wide(6.8)),
        Part::new([2.3, 2.96, 6.1, 8.0], 7.2, 0.35, Crown::Deep(10.0)),
    ],
    walls: &[
        (
            On::Front(2.95),
            &[
                hole(Kind::Glazed, &[3.9], 0.48, [0.0, 2.15]),
                sash(&[6.46, 9.29], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(14.2), &[sash(&[3.63, 6.46, 9.29], 0.46, [4.35, 6.3])]),
        (
            On::Left(2.22),
            &[
                sash(&[4.36, 7.17, 9.98, 12.79], 0.46, [0.65, 2.75]),
                sash(&[4.36, 7.17, 9.98, 12.79], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Right(10.7),
            &[
                sash(&[4.36, 7.17, 9.98, 12.79], 0.46, [0.65, 2.75]),
                sash(&[12.07], 0.46, [4.35, 6.3]),
            ],
        ),
        (On::Back(18.8), &[sash(&[3.73, 6.76, 9.79], 0.46, [0.65, 2.75])]),
        (On::Left(2.22), &[sash(&[16.5], 0.46, [0.65, 2.75])]),
        (On::Right(11.3), &[sash(&[16.5], 0.46, [0.65, 2.75])]),
        (On::Front(29.2), &[sash(&[1.69, 4.52, 7.34], 0.46, [0.65, 2.75])]),
        (
            On::Back(37.1),
            &[
                hole(Kind::Glazed, &[4.52], 0.45, [0.0, 2.1]),
                sash(&[1.69, 7.34], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.28),
            &[
                sash(&[30.52, 33.15, 35.78], 0.46, [0.65, 2.75]),
                sash(&[33.15], 0.36, [4.95, 5.81]),
            ],
        ),
        (
            On::Right(8.75),
            &[
                sash(&[30.52, 33.15, 35.78], 0.46, [0.65, 2.75]),
                sash(&[33.15], 0.36, [4.95, 5.81]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.22, 0.0, 12.94, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.11),
            posts: &[
                [2.52, 0.3],
                [5.05, 0.3],
                [7.58, 0.3],
                [10.11, 0.3],
                [12.64, 0.3],
                [2.52, 2.85],
                [12.64, 2.85],
            ],
            rails: &[
                &[[5.25, 0.3], [7.38, 0.3]],
                &[[7.78, 0.3], [9.91, 0.3]],
                &[[10.31, 0.3], [12.44, 0.3]],
                &[[2.52, 0.5], [2.52, 2.65]],
                &[[12.64, 0.5], [12.64, 2.65]],
            ],
            steps: &[([3.9, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.7, 2.95, 12.94, 10.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.11),
            posts: &[[12.64, 3.25], [12.64, 6.58], [12.64, 9.9], [11.0, 9.7]],
            rails: &[
                &[[12.64, 3.45], [12.64, 6.38]],
                &[[12.64, 6.78], [12.64, 9.7]],
                &[[11.2, 9.7], [12.44, 9.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.72, 37.1, 5.32, 38.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.52, 38.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [7.4, 8.6],
        half: [0.5, 0.4],
        top: 12.2,
        ink: C(0xa04a34),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (Mat::RedPaver, &[[0.1, 21.3], [6.4, 21.3], [6.4, 27.4], [0.1, 27.4]]),
            (Mat::Asphalt, &[[9.2, 29.4], [13.6, 29.4], [13.6, 37.0], [9.2, 37.0]]),
        ],
        paths: &[(Mat::RedPaver, &[[3.9, -1.5], [3.9, -4.15]], 1.4)],
        trees: &[
            [-1341.0, 1440.0, 2.5, 19.2],
            [-1340.0, 1453.5, 2.0, 20.1],
            [-1342.5, 1444.5, 2.5, 19.3],
        ],
        lot: &[
            [-1339.3, 1434.7],
            [-1353.8, 1434.7],
            [-1353.8, 1468.1],
            [-1338.3, 1468.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1580",
    storeys: &[[0.0, 3.35], [3.7, 6.7]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [2.22, 2.95, 4.62, 14.2],
        }, // hall
        Section {
            level: 0,
            plan: [4.62, 2.95, 10.7, 8.58],
        }, // living
        Section {
            level: 0,
            plan: [4.62, 8.58, 10.7, 14.2],
        }, // dining
        Section {
            level: 0,
            plan: [2.22, 14.2, 11.3, 18.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [2.22, 2.95, 4.62, 11.8],
        }, // landing
        Section {
            level: 1,
            plan: [2.22, 11.8, 4.62, 14.2],
        }, // bath
        Section {
            level: 1,
            plan: [4.62, 2.95, 10.7, 8.58],
        }, // bed
        Section {
            level: 1,
            plan: [4.62, 8.58, 10.7, 14.2],
        }, // bed
    ],
};
