//! 1074 Georgia Avenue: a cream house of 1831 with one storey over a high base, a bay and a porch with thin columns, behind two very large magnolias.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0242"],
    address: "1074 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream walls, pinkish trim, dark green shutters, bay with brackets, porch with thin columns, white balusters, wide steps, brick walk, clipped hedge, two magnolias",
            known: Known::Seen,
            from: "Photos of 2025 in a county planning packet",
        },
        Evidence {
            what: "Grey roofs, white flat part behind with machines",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of several flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-785.7, 180.2));

pub static HOME: Home = Home {
    at: [-781.45, 163.49, 148.4],
    floor: 34.91,
    coat: Coat {
        wall: C(0xefe4c8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xe6cbbb),
        shutter: C(0x24382d),
        roof: C(0x7f8285),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.53, 2.6, 16.38, 18.6], 4.5, 0.35, Crown::Hip(7.4)),
        Part::new([16.38, 6.17, 24.76, 18.59], 4.5, 0.35, Crown::Hip(6.8)),
        Part::new([1.53, 18.6, 16.38, 22.28], 4.2, 0.12, Crown::Flat(0.0)),
        Part::new([24.76, 11.28, 28.5, 18.59], 3.9, 0.35, Crown::Hip(5.3)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[9.0], 0.48, [0.0, 2.15]),
                sash(&[3.01, 5.99, 11.92, 14.89], 0.46, [0.65, 2.75]).shutters(),
            ],
        ),
        (
            On::Left(1.53),
            &[sash(&[4.2, 7.4, 10.6, 13.8, 17.0], 0.46, [0.65, 2.75])],
        ),
        (On::Right(16.38), &[sash(&[4.3], 0.46, [0.65, 2.75])]),
        (
            On::Front(6.17),
            &[sash(&[17.78, 20.57, 23.36], 0.46, [0.65, 2.75]).shutters()],
        ),
        (On::Back(18.59), &[sash(&[17.78, 20.57, 23.36], 0.46, [0.65, 2.75])]),
        (On::Right(24.76), &[sash(&[7.42, 9.92], 0.46, [0.65, 2.75])]),
        (
            On::Back(22.28),
            &[
                hole(Kind::Glazed, &[8.96], 0.45, [0.0, 2.1]),
                sash(&[3.01, 5.99, 11.92, 14.89], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(1.53), &[sash(&[20.44], 0.46, [0.65, 2.75])]),
        (On::Right(16.38), &[sash(&[20.44], 0.46, [0.65, 2.75])]),
        (On::Front(11.28), &[sash(&[26.63], 0.46, [0.65, 2.75]).shutters()]),
        (On::Back(18.59), &[sash(&[26.63], 0.46, [0.65, 2.75])]),
        (On::Right(28.5), &[sash(&[13.11, 16.76], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [4.2, -0.2, 13.8, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.1),
            posts: &[
                [4.5, 0.1],
                [7.5, 0.1],
                [10.5, 0.1],
                [13.5, 0.1],
                [4.5, 2.5],
                [13.5, 2.5],
            ],
            rails: &[
                &[[4.7, 0.1], [7.3, 0.1]],
                &[[10.7, 0.1], [13.3, 0.1]],
                &[[4.5, 0.3], [4.5, 2.3]],
                &[[13.5, 0.3], [13.5, 2.3]],
            ],
            steps: &[([9.0, -0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.15, 22.28, 9.76, 23.38],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.96, 23.38], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.3, 9.4],
            half: [0.5, 0.4],
            top: 9.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.6, 9.5],
            half: [0.5, 0.4],
            top: 9.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.9, 18.2],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[9.0, -1.7], [9.0, -20.35]], 1.4)],
        shrubs: &[
            ([25.3, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([20.9, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([20.9, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([26.4, -1.1], 0.5, 1.24, Mat::DarkLeaf),
        ],
        trees: &[
            [-768.0, 189.0, 7.0, 20.6],
            [-758.5, 186.0, 7.0, 20.5],
            [-797.5, 175.0, 4.5, 19.4],
            [-796.0, 160.0, 7.0, 19.0],
            [-779.5, 199.5, 7.0, 18.1],
            [-786.0, 198.0, 7.0, 18.1],
            [-789.5, 202.0, 6.0, 16.3],
            [-766.5, 172.0, 7.0, 13.7],
            [-771.0, 174.0, 3.0, 13.5],
            [-773.5, 165.5, 4.5, 11.8],
            [-768.0, 153.0, 5.5, 9.7],
            [-778.5, 144.5, 7.0, 8.2],
            [-774.5, 157.0, 5.0, 7.3],
            [-773.0, 144.0, 3.5, 6.8],
            [-762.5, 158.5, 3.5, 6.3],
            [-779.0, 161.0, 3.0, 4.4],
        ],
        lot: &[[-745.7, 188.5], [-773.5, 138.7], [-809.9, 165.7], [-786.3, 212.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_1074",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.05, 2.6, 9.95, 18.6],
        }, // hall
        Section {
            level: 0,
            plan: [1.53, 2.6, 8.05, 8.08],
        }, // living
        Section {
            level: 0,
            plan: [1.53, 8.08, 8.05, 12.24],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.53, 12.24, 8.05, 14.5],
        }, // bath
        Section {
            level: 0,
            plan: [1.53, 14.5, 8.05, 18.6],
        }, // bed
        Section {
            level: 0,
            plan: [9.95, 2.6, 16.38, 8.08],
        }, // living
        Section {
            level: 0,
            plan: [9.95, 8.08, 16.38, 12.24],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.95, 12.24, 16.38, 14.5],
        }, // bath
        Section {
            level: 0,
            plan: [9.95, 14.5, 16.38, 18.6],
        }, // bed
        Section {
            level: 0,
            plan: [16.38, 6.17, 24.76, 18.59],
        }, // bed
        Section {
            level: 0,
            plan: [1.53, 18.6, 16.38, 22.28],
        }, // bed
        Section {
            level: 0,
            plan: [24.76, 11.28, 28.5, 18.59],
        }, // store
    ],
};
