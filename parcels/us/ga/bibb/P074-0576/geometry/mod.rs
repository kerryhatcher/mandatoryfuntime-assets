//! 1622 Lawton Avenue: a wide low house under a brown hip roof with gables.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0576"],
    address: "1622 Lawton Ave",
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

crate::home_detail!(Vec2::new(-1395.5, 1445.9));

pub static HOME: Home = Home {
    at: [-1388.57, 1432.82, 179.3],
    floor: 32.81,
    coat: Coat {
        wall: C(0xe4dcc4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a7c6c),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([1.16, 3.6, 14.03, 22.4], 3.7, 0.35, Crown::Hip(7.6))],
    walls: &[
        (
            On::Front(3.6),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[2.77, 5.99, 9.2, 12.42], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(22.4),
            &[
                hole(Kind::Glazed, &[9.2], 0.45, [0.0, 2.1]),
                sash(&[2.77, 5.99, 12.42], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.16),
            &[sash(&[5.17, 8.3, 11.43, 14.57, 17.7, 20.83], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(14.03),
            &[sash(&[5.17, 8.3, 11.43, 14.57, 17.7, 20.83], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.16, 1.1, 14.03, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [1.46, 1.4],
                [3.91, 1.4],
                [6.37, 1.4],
                [8.82, 1.4],
                [11.28, 1.4],
                [13.73, 1.4],
                [1.46, 3.5],
                [13.73, 3.5],
            ],
            rails: &[
                &[[1.66, 1.4], [3.71, 1.4]],
                &[[4.11, 1.4], [6.17, 1.4]],
                &[[9.02, 1.4], [11.08, 1.4]],
                &[[11.48, 1.4], [13.53, 1.4]],
                &[[1.46, 1.6], [1.46, 3.3]],
                &[[13.73, 1.6], [13.73, 3.3]],
            ],
            steps: &[([7.6, 1.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.4, 22.4, 10.0, 23.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.2, 23.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.9, 15.2],
        half: [0.5, 0.4],
        top: 8.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.6, -0.4], [7.6, -2.8]], 1.4)],
        shrubs: &[
            ([11.0, 0.0], 0.5, 1.52, Mat::DarkLeaf),
            ([15.4, -1.1], 0.5, 1.41, Mat::DarkLeaf),
            ([15.4, 0.0], 0.5, 1.35, Mat::DarkLeaf),
            ([15.4, 1.1], 0.5, 0.94, Mat::DarkLeaf),
            ([13.2, 0.0], 0.5, 1.57, Mat::DarkLeaf),
            ([14.3, 0.0], 0.5, 1.21, Mat::DarkLeaf),
        ],
        trees: &[[-1406.0, 1443.5, 2.0, 2.7]],
        lot: &[
            [-1388.9, 1430.3],
            [-1406.2, 1430.4],
            [-1406.0, 1467.2],
            [-1388.8, 1467.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1622",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.65, 3.6, 8.5, 22.4],
        }, // hall
        Section {
            level: 0,
            plan: [1.16, 3.6, 6.65, 9.78],
        }, // living
        Section {
            level: 0,
            plan: [1.16, 9.78, 6.65, 15.23],
        }, // bed
        Section {
            level: 0,
            plan: [1.16, 15.23, 6.65, 17.0],
        }, // bath
        Section {
            level: 0,
            plan: [1.16, 17.0, 6.65, 22.4],
        }, // bed
        Section {
            level: 0,
            plan: [8.5, 3.6, 14.03, 8.99],
        }, // dining
        Section {
            level: 0,
            plan: [8.5, 8.99, 14.03, 13.92],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.5, 13.92, 14.03, 17.02],
        }, // bath
        Section {
            level: 0,
            plan: [8.5, 17.02, 14.03, 22.4],
        }, // bed
    ],
};
