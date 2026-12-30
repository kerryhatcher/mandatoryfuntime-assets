//! 1625 Coleman Avenue: a house of two storeys with a hipped front, a long wing behind and a porch round one corner.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0419"],
    address: "1625 Coleman Ave",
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
            what: "The rooms: a listing tells of 5 bedrooms and 3 baths and a half, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1393.6, 1556.2));

pub static HOME: Home = Home {
    at: [-1401.61, 1567.42, -0.7],
    floor: 36.94,
    coat: Coat {
        wall: C(0xd7dde0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a7c7d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.9, 2.45, 12.46, 14.4], 6.74, 0.35, Crown::Hip(10.63)),
        Part::new([3.7, 14.4, 12.46, 24.3], 2.96, 0.35, Crown::Deep(6.47)),
        Part::new([12.46, 2.1, 13.77, 7.0], 7.25, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.45),
            &[
                hole(Kind::Glazed, &[8.3], 0.48, [0.0, 2.15]),
                sash(&[4.49, 10.87], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(14.4), &[sash(&[4.49, 7.68, 10.87], 0.46, [4.12, 5.87])]),
        (
            On::Left(2.9),
            &[
                sash(&[3.94, 6.93, 9.92, 12.91], 0.46, [0.65, 2.55]),
                sash(&[5.94, 9.33, 12.71], 0.46, [4.12, 5.87]),
            ],
        ),
        (
            On::Right(12.46),
            &[
                sash(&[8.74, 12.51], 0.46, [0.65, 2.55]),
                sash(&[8.74, 12.51], 0.46, [4.12, 5.87]),
            ],
        ),
        (
            On::Back(24.3),
            &[
                hole(Kind::Glazed, &[8.08], 0.45, [0.0, 2.1]),
                sash(&[5.16, 11.0], 0.46, [0.65, 2.55]),
                sash(&[8.08], 0.36, [3.31, 4.41]),
            ],
        ),
        (On::Left(3.7), &[sash(&[16.05, 19.35, 22.65], 0.46, [0.65, 2.55])]),
        (On::Right(12.46), &[sash(&[16.05, 19.35, 22.65], 0.46, [0.65, 2.55])]),
        (
            On::Front(2.1),
            &[sash(&[13.12], 0.46, [0.65, 2.75]), sash(&[13.12], 0.46, [4.37, 6.32])],
        ),
        (
            On::Back(7.0),
            &[sash(&[13.12], 0.46, [0.65, 2.75]), sash(&[13.12], 0.46, [4.37, 6.32])],
        ),
        (
            On::Right(13.77),
            &[
                sash(&[3.33, 5.78], 0.46, [0.65, 2.75]),
                sash(&[3.33, 5.78], 0.46, [4.37, 6.32]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 12.46, 2.45],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.3, 0.3],
                [3.26, 0.3],
                [6.23, 0.3],
                [7.25, 0.3],
                [9.35, 0.3],
                [12.16, 0.3],
                [0.3, 2.35],
                [12.16, 2.35],
            ],
            rails: &[
                &[[0.5, 0.3], [3.06, 0.3]],
                &[[3.46, 0.3], [6.03, 0.3]],
                &[[6.43, 0.3], [7.05, 0.3]],
                &[[9.55, 0.3], [11.96, 0.3]],
                &[[0.3, 0.5], [0.3, 2.15]],
                &[[12.16, 0.5], [12.16, 2.15]],
            ],
            steps: &[([8.3, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 2.45, 2.9, 4.25],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[[0.3, 2.75], [0.3, 4.15], [2.6, 3.95]],
            rails: &[&[[0.3, 2.95], [0.3, 3.95]], &[[0.5, 3.95], [2.4, 3.95]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.28, 24.3, 8.88, 25.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.08, 25.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.5, 6.0],
        half: [0.5, 0.4],
        top: 10.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Dirt, &[[-3.4, -3.8], [-0.8, -3.8], [-0.8, 24.0], [-3.4, 24.0]])],
        paths: &[(Mat::Concrete, &[[8.3, -1.5], [8.3, -4.65]], 1.4)],
        shrubs: &[([13.2, -2.2], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[[-1393.0, 1536.5, 3.0, 16.1]],
        lot: &[
            [-1388.6, 1536.1],
            [-1405.7, 1536.1],
            [-1405.1, 1571.3],
            [-1388.2, 1571.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "coleman_ave_1625",
    storeys: &[[0.0, 3.32], [3.67, 6.47]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.1, 2.45, 9.5, 14.4],
        }, // hall
        Section {
            level: 0,
            plan: [2.9, 2.45, 7.1, 7.84],
        }, // living
        Section {
            level: 0,
            plan: [2.9, 7.84, 7.1, 12.24],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.9, 12.24, 7.1, 14.4],
        }, // half
        Section {
            level: 0,
            plan: [9.5, 2.45, 12.46, 8.07],
        }, // dining
        Section {
            level: 0,
            plan: [9.5, 8.07, 12.46, 14.4],
        }, // bed
        Section {
            level: 1,
            plan: [7.0, 2.45, 9.5, 12.2],
        }, // landing
        Section {
            level: 1,
            plan: [2.9, 2.45, 7.0, 6.6],
        }, // bed
        Section {
            level: 1,
            plan: [2.9, 6.6, 7.0, 10.16],
        }, // bed
        Section {
            level: 1,
            plan: [2.9, 10.16, 7.0, 12.03],
        }, // bath
        Section {
            level: 1,
            plan: [2.9, 12.03, 7.0, 14.4],
        }, // bath
        Section {
            level: 1,
            plan: [9.5, 2.45, 12.46, 7.14],
        }, // bed
        Section {
            level: 1,
            plan: [9.5, 7.14, 12.46, 9.71],
        }, // bath
        Section {
            level: 1,
            plan: [9.5, 9.71, 12.46, 14.4],
        }, // bed
        Section {
            level: 1,
            plan: [7.0, 12.2, 9.5, 14.4],
        }, // bath
    ],
};
