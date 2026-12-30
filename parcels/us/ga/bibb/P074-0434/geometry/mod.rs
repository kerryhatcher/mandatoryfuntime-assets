//! 1635 Lawton Avenue: a large low house with a flat white roof over its middle and a hipped porch.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0434"],
    address: "1635 Lawton Ave",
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
            what: "The rooms: a listing tells of 4 bedrooms and 4 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1408.3, 1399.8));

pub static HOME: Home = Home {
    at: [-1416.42, 1409.63, -1.0],
    floor: 31.99,
    coat: Coat {
        wall: C(0xdedbd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x9d9e9e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [0.25, 2.4, 12.84, 13.0],
            3.6,
            0.35,
            Crown::Deck([2.4, 5.0, 10.7, 12.0], 5.9),
        ),
        Part::new([7.6, 13.0, 12.84, 19.0], 3.7, 0.35, Crown::Deep(5.7)),
        Part::new([5.7, 19.0, 12.84, 22.7], 2.4, 0.35, Crown::Hip(3.4)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15]),
                sash(&[1.82, 4.97, 11.27], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(13.0), &[sash(&[2.05, 5.65], 0.46, [0.65, 2.75])]),
        (On::Left(0.25), &[sash(&[4.17, 7.7, 11.23], 0.46, [0.65, 2.75])]),
        (On::Right(12.84), &[sash(&[4.17, 7.7, 11.23], 0.46, [0.65, 2.75])]),
        (On::Front(13.0), &[sash(&[10.22], 0.36, [4.05, 4.8])]),
        (On::Back(19.0), &[sash(&[10.22], 0.36, [4.05, 4.8])]),
        (On::Left(7.6), &[sash(&[14.5, 17.5], 0.46, [0.65, 2.75])]),
        (On::Right(12.84), &[sash(&[14.5, 17.5], 0.46, [0.65, 2.75])]),
        (On::Front(19.0), &[sash(&[6.6], 0.42, [0.65, 2.05])]),
        (
            On::Back(22.7),
            &[
                hole(Kind::Glazed, &[11.05], 0.45, [0.0, 2.1]),
                sash(&[7.49], 0.42, [0.65, 2.05]),
            ],
        ),
        (On::Left(5.7), &[sash(&[20.85], 0.42, [0.65, 2.05])]),
        (On::Right(12.84), &[sash(&[20.85], 0.42, [0.65, 2.05])]),
    ],
    porches: &[
        Porch {
            deck: [5.6, 0.0, 12.84, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[[5.9, 0.3], [9.22, 0.3], [12.54, 0.3], [5.9, 2.3], [12.54, 2.3]],
            rails: &[
                &[[9.42, 0.3], [12.34, 0.3]],
                &[[5.9, 0.5], [5.9, 2.1]],
                &[[12.54, 0.5], [12.54, 2.1]],
            ],
            steps: &[([7.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.25, 22.7, 11.86, 23.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.05, 23.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [11.0, 9.4],
        half: [0.5, 0.4],
        top: 7.9,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.2, -1.5], [7.2, -5.9]], 1.4)],
        trees: &[[-1412.5, 1385.0, 3.5, 11.8], [-1417.5, 1377.5, 7.0, 8.9]],
        lot: &[
            [-1402.6, 1375.1],
            [-1418.0, 1375.1],
            [-1417.7, 1411.8],
            [-1402.9, 1411.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1635",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.3, 2.4, 8.15, 13.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.25, 2.4, 6.3, 6.48],
        }, // living
        Section {
            level: 0,
            plan: [0.25, 6.48, 6.3, 9.74],
        }, // bed
        Section {
            level: 0,
            plan: [0.25, 9.74, 6.3, 13.0],
        }, // bed
        Section {
            level: 0,
            plan: [8.15, 2.4, 12.84, 6.56],
        }, // bed
        Section {
            level: 0,
            plan: [8.15, 6.56, 12.84, 8.84],
        }, // bath
        Section {
            level: 0,
            plan: [8.15, 8.84, 12.84, 13.0],
        }, // bed
        Section {
            level: 0,
            plan: [7.6, 13.0, 12.84, 19.0],
        }, // kitchen
    ],
};
