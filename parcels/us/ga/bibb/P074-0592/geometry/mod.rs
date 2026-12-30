//! 1262 Linden Avenue: a low blue-lavender house of 1900 with a front gable and a porch on square posts, and a garage of 1956 with a flat over it behind.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0592"],
    address: "1262 Linden Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue-lavender boards, white trim, gable with a pointed vent, porch with square posts and no rail, four dark windows and a door, steps with white blocks beside them, walk, beds with crape myrtles",
            known: Known::Seen,
            from: "Photo of a sales listing, looked at only",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1325.5, 1511.2)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1344.9, 1507.7));

pub static HOME: Home = Home {
    at: [-1354.20, 1502.30, 89.9],
    floor: 34.41,
    coat: Coat {
        wall: C(0x7f86b8),
        boards: Some(0.14),
        base: C(0xd8d8d8),
        trim: C(0xf4f4f2),
        shutter: C(0x2a302e),
        roof: C(0x83868a),
        door: C(0xe8e9ee),
    },
    parts: &[
        Part::new([0.18, 2.7, 12.3, 15.9], 3.3, 0.35, Crown::Hip(6.0)),
        Part::new([0.18, 15.9, 9.1, 19.0], 2.6, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([5.15, 23.4, 13.7, 32.3], 4.6, 0.35, Crown::Deep(6.1)),
        Part::new([3.11, 25.9, 5.15, 30.0], 2.82, 0.35, Crown::Shed(On::Right(0.0), 3.48)),
        Part::new([3.3, 0.6, 9.1, 6.0], 3.5, 0.35, Crown::Deep(5.7)).on(2.82),
    ],
    walls: &[
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[1.7, 4.72, 7.76, 10.79], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(15.9), &[sash(&[10.64], 0.46, [0.65, 2.55])]),
        (On::Left(0.18), &[sash(&[4.35, 7.65, 10.95, 14.25], 0.46, [0.65, 2.55])]),
        (
            On::Right(12.3),
            &[sash(&[4.35, 7.65, 10.95, 14.25], 0.46, [0.65, 2.55])],
        ),
        (On::Back(19.0), &[sash(&[1.67, 4.64, 7.61], 0.42, [0.65, 2.25])]),
        (On::Left(0.18), &[sash(&[17.45], 0.42, [0.65, 2.25])]),
        (On::Right(9.1), &[sash(&[17.45], 0.42, [0.65, 2.25])]),
        (
            On::Back(32.3),
            &[
                hole(Kind::Glazed, &[9.43], 0.45, [0.0, 2.1]),
                sash(&[6.58, 12.27], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(5.15), &[sash(&[24.88, 27.85, 30.82], 0.46, [0.65, 2.75])]),
        (On::Right(13.7), &[sash(&[24.88, 27.85, 30.82], 0.46, [0.65, 2.75])]),
        (
            On::Front(23.4),
            &[
                hole(Kind::Garage, &[7.29], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[11.57], 1.25, [-0.65, 1.5]),
            ],
        ),
        (On::Front(25.9), &[hole(Kind::Door, &[4.13], 0.42, [-0.65, 1.3])]),
    ],
    porches: &[
        Porch {
            deck: [0.18, 0.2, 12.3, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.48, 0.5],
                [3.36, 0.5],
                [5.15, 0.5],
                [7.25, 0.5],
                [9.12, 0.5],
                [12.0, 0.5],
                [0.48, 2.6],
                [12.0, 2.6],
            ],
            steps: &[([6.2, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.62, 32.3, 10.23, 33.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.43, 33.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.4, 3.1],
        half: [0.5, 0.4],
        top: 7.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[0.4, -2.6], [5.2, -2.6], [5.2, -0.4], [0.4, -0.4]],
            &[[7.2, -2.6], [12.2, -2.6], [12.2, -0.4], [7.2, -0.4]],
        ],
        trees: &[[-1321.0, 1514.0, 1.5, 9.4]],
        lot: &[
            [-1320.9, 1500.0],
            [-1353.7, 1499.7],
            [-1353.7, 1515.3],
            [-1320.6, 1515.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1262",
    storeys: &[[0.0, 2.79]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 2.7, 7.1, 15.9],
        }, // hall
        Section {
            level: 0,
            plan: [0.18, 2.7, 5.4, 6.45],
        }, // dining
        Section {
            level: 0,
            plan: [0.18, 6.45, 5.4, 10.27],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.18, 10.27, 5.4, 12.33],
        }, // bath
        Section {
            level: 0,
            plan: [0.18, 12.33, 5.4, 15.9],
        }, // bed
        Section {
            level: 0,
            plan: [7.1, 2.7, 12.3, 6.99],
        }, // living
        Section {
            level: 0,
            plan: [7.1, 6.99, 12.3, 10.27],
        }, // bed
        Section {
            level: 0,
            plan: [7.1, 10.27, 12.3, 12.43],
        }, // bath
        Section {
            level: 0,
            plan: [7.1, 12.43, 12.3, 15.9],
        }, // bed
    ],
};
