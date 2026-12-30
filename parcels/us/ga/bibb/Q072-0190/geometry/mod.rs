//! 1072 Walnut Street: a broad low house under a grey roof with gables, with a wide lawn before it, now two flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0190"],
    address: "1072 Walnut St",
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
            what: "The rooms: a listing tells of flats of 2 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-890.7, -183.5));

pub static HOME: Home = Home {
    at: [-881.40, -190.75, 178.0],
    floor: 29.90,
    coat: Coat {
        wall: C(0xd6d0be),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7d7d7c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.89, 2.4, 18.16, 12.27], 3.3, 0.35, Crown::Hip(6.0)),
        Part::new([4.93, 12.27, 14.3, 16.1], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.2)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[9.4], 0.48, [0.0, 2.15]),
                sash(&[2.33, 5.21, 8.09, 10.96, 13.84, 16.72], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(12.27), &[sash(&[2.79, 16.22], 0.46, [0.65, 2.55])]),
        (On::Left(0.89), &[sash(&[4.04, 7.33, 10.62], 0.46, [0.65, 2.55])]),
        (On::Right(18.16), &[sash(&[4.04, 7.33, 10.62], 0.46, [0.65, 2.55])]),
        (
            On::Back(16.1),
            &[
                hole(Kind::Glazed, &[9.62], 0.45, [0.0, 2.1]),
                sash(&[6.49, 12.74], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(4.93), &[sash(&[14.19], 0.46, [0.65, 2.55])]),
        (On::Right(14.3), &[sash(&[14.19], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [5.0, 0.2, 14.0, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.5),
            post: Post::Square(0.14),
            posts: &[
                [5.3, 0.5],
                [8.1, 0.5],
                [10.9, 0.5],
                [13.7, 0.5],
                [5.3, 2.3],
                [13.7, 2.3],
            ],
            rails: &[
                &[[5.5, 0.5], [7.9, 0.5]],
                &[[11.1, 0.5], [13.5, 0.5]],
                &[[5.3, 0.7], [5.3, 2.1]],
                &[[13.7, 0.7], [13.7, 2.1]],
            ],
            steps: &[([9.4, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.81, 16.1, 10.42, 17.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.62, 17.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.72, 9.12],
        half: [0.5, 0.4],
        top: 6.41,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[9.4, -1.3], [9.4, -14.45]], 1.4)],
        trees: &[
            [-881.0, -172.0, 5.5, 19.2],
            [-901.5, -177.0, 5.0, 12.8],
            [-902.5, -184.5, 3.0, 11.3],
            [-901.0, -180.5, 4.0, 12.1],
            [-888.0, -192.0, 1.5, 4.1],
        ],
        lot: &[[-884.4, -196.4], [-904.5, -196.3], [-900.6, -161.9], [-876.5, -161.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1072",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.4, 2.4, 10.3, 12.27],
        }, // hall
        Section {
            level: 0,
            plan: [0.89, 2.4, 7.4, 6.08],
        }, // living
        Section {
            level: 0,
            plan: [0.89, 6.08, 7.4, 9.32],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.89, 9.32, 7.4, 12.27],
        }, // bed
        Section {
            level: 0,
            plan: [10.3, 2.4, 18.16, 5.56],
        }, // living
        Section {
            level: 0,
            plan: [10.3, 5.56, 18.16, 8.35],
        }, // kitchen
        Section {
            level: 0,
            plan: [10.3, 8.35, 18.16, 9.74],
        }, // bath
        Section {
            level: 0,
            plan: [10.3, 9.74, 18.16, 12.27],
        }, // bed
    ],
};
