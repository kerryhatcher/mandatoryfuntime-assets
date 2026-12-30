//! 1148 Linden Avenue: a low house almost hidden under a big tree.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0380"],
    address: "1148 Linden Ave",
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
            what: "The rooms: a listing tells of 2 bedrooms and 1 bath, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1343.2, 1351.2));

pub static HOME: Home = Home {
    at: [-1352.95, 1345.36, 89.4],
    floor: 32.71,
    coat: Coat {
        wall: C(0xe5dfcc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a7d80),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.4, 10.7, 15.3], 3.7, 0.35, Crown::Hip(7.0)),
        Part::new([4.4, 15.3, 10.7, 18.3], 3.7, 0.35, Crown::Deep(5.2)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[1.78, 8.92], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(15.3), &[sash(&[2.1], 0.46, [0.65, 2.75])]),
        (On::Left(0.0), &[sash(&[4.01, 7.24, 10.46, 13.69], 0.46, [0.65, 2.75])]),
        (
            On::Right(10.7),
            &[sash(&[4.01, 7.24, 10.46, 13.69], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(18.3),
            &[
                hole(Kind::Glazed, &[9.12], 0.45, [0.0, 2.1]),
                sash(&[5.97], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(4.4), &[sash(&[16.8], 0.46, [0.65, 2.75])]),
        (On::Right(10.7), &[sash(&[16.8], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 10.7, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [0.3, 0.3],
                [2.82, 0.3],
                [4.35, 0.3],
                [6.45, 0.3],
                [7.87, 0.3],
                [10.4, 0.3],
                [0.3, 2.3],
                [10.4, 2.3],
            ],
            rails: &[
                &[[0.5, 0.3], [2.62, 0.3]],
                &[[3.02, 0.3], [4.15, 0.3]],
                &[[6.65, 0.3], [7.67, 0.3]],
                &[[8.07, 0.3], [10.2, 0.3]],
                &[[0.3, 0.5], [0.3, 2.1]],
                &[[10.4, 0.5], [10.4, 2.1]],
            ],
            steps: &[([5.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.32, 18.3, 9.93, 19.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.12, 19.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.3, 6.7],
        half: [0.5, 0.4],
        top: 8.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[
            [-1330.1, 1343.1],
            [-1356.1, 1342.8],
            [-1356.0, 1358.4],
            [-1329.7, 1357.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1148",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.45, 2.4, 6.35, 15.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.4, 4.45, 9.57],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 9.57, 4.45, 15.3],
        }, // bed
        Section {
            level: 0,
            plan: [6.35, 2.4, 10.7, 7.91],
        }, // dining
        Section {
            level: 0,
            plan: [6.35, 7.91, 10.7, 9.79],
        }, // bath
        Section {
            level: 0,
            plan: [6.35, 9.79, 10.7, 15.3],
        }, // bed
        Section {
            level: 0,
            plan: [4.4, 15.3, 10.7, 18.3],
        }, // kitchen
    ],
};
