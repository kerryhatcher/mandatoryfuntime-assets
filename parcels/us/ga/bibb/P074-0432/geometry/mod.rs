//! 1661 Lawton Avenue: a wide low house under a grey hip roof with a porch across its front.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0432"],
    address: "1661 Lawton Ave",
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
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1440.1, 1401.6));

pub static HOME: Home = Home {
    at: [-1447.20, 1410.43, -1.0],
    floor: 31.26,
    coat: Coat {
        wall: C(0xe6e2d4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7b7e80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.67, 2.8, 12.46, 13.0], 3.5, 0.35, Crown::Hip(6.9)),
        Part::new([0.67, 13.0, 4.16, 17.0], 3.3, 0.35, Crown::Deep(4.8)),
        Part::new([8.1, 13.0, 12.46, 20.2], 3.3, 0.35, Crown::Deep(5.2)),
    ],
    walls: &[
        (
            On::Front(2.8),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[2.14, 5.09, 10.99], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(13.0), &[sash(&[5.37], 0.46, [0.65, 2.75])]),
        (On::Left(0.67), &[sash(&[4.5, 7.9, 11.3], 0.46, [0.65, 2.75])]),
        (On::Right(12.46), &[sash(&[4.5, 7.9, 11.3], 0.46, [0.65, 2.75])]),
        (On::Back(17.0), &[sash(&[2.42], 0.46, [0.65, 2.55])]),
        (On::Left(0.67), &[sash(&[15.0], 0.46, [0.65, 2.55])]),
        (On::Right(4.16), &[sash(&[15.0], 0.46, [0.65, 2.55])]),
        (On::Front(13.0), &[sash(&[10.28], 0.36, [3.65, 4.35])]),
        (
            On::Back(20.2),
            &[
                hole(Kind::Glazed, &[10.28], 0.45, [0.0, 2.1]),
                sash(&[10.28], 0.36, [3.65, 4.35]),
            ],
        ),
        (On::Left(8.1), &[sash(&[14.8, 18.4], 0.46, [0.65, 2.55])]),
        (On::Right(12.46), &[sash(&[14.8, 18.4], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.67, 0.0, 12.46, 2.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [0.97, 0.3],
                [3.77, 0.3],
                [5.95, 0.3],
                [8.05, 0.3],
                [9.36, 0.3],
                [12.16, 0.3],
                [0.97, 2.7],
                [12.16, 2.7],
            ],
            rails: &[
                &[[1.17, 0.3], [3.57, 0.3]],
                &[[3.97, 0.3], [5.75, 0.3]],
                &[[8.25, 0.3], [9.16, 0.3]],
                &[[9.56, 0.3], [11.96, 0.3]],
                &[[0.97, 0.5], [0.97, 2.5]],
                &[[12.16, 0.5], [12.16, 2.5]],
            ],
            steps: &[([7.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.48, 20.2, 11.08, 21.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.28, 21.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.9, 7.9],
        half: [0.5, 0.4],
        top: 7.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.5], [7.0, -5.65]], 1.4)],
        trees: &[
            [-1445.0, 1384.5, 7.0, 19.4],
            [-1435.5, 1378.5, 7.0, 19.5],
            [-1448.0, 1390.0, 3.5, 17.5],
            [-1435.0, 1387.0, 3.0, 14.4],
        ],
        lot: &[
            [-1433.8, 1375.2],
            [-1448.8, 1375.2],
            [-1448.5, 1412.0],
            [-1432.9, 1411.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1661",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.05, 2.8, 7.95, 13.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.67, 2.8, 6.05, 7.2],
        }, // living
        Section {
            level: 0,
            plan: [0.67, 7.2, 6.05, 9.36],
        }, // bath
        Section {
            level: 0,
            plan: [0.67, 9.36, 6.05, 13.0],
        }, // bed
        Section {
            level: 0,
            plan: [7.95, 2.8, 12.46, 8.57],
        }, // dining
        Section {
            level: 0,
            plan: [7.95, 8.57, 12.46, 13.0],
        }, // bed
        Section {
            level: 0,
            plan: [8.1, 13.0, 12.46, 17.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.1, 17.7, 12.46, 20.2],
        }, // bath
        Section {
            level: 0,
            plan: [0.67, 13.0, 4.16, 17.0],
        }, // bed
    ],
};
