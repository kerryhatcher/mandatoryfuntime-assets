//! 976 Georgia Avenue: a house of 1905 with two storeys and many gables, now eight flats.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0227"],
    address: "976 Georgia Ave",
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
            what: "Grey roofs with many gables, red brick chimneys, the white two-storey porch behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of eight flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-640.7, 75.7));

pub static HOME: Home = Home {
    at: [-639.60, 58.04, 155.7],
    floor: 27.27,
    coat: Coat {
        wall: C(0xdcd8cb),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7f8386),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.31, 2.77, 14.0, 20.18], 7.6, 0.35, Crown::Hip(13.0)),
        Part::new([5.74, 20.18, 11.62, 28.26], 8.0, 0.12, Crown::Flat(0.0)),
        Part::new([8.4, 2.3, 13.6, 10.0], 7.62, 0.35, Crown::Deep(11.8)),
        Part::new([0.0, 7.0, 5.0, 12.1], 7.62, 0.35, Crown::Wide(11.4)),
    ],
    walls: &[
        (
            On::Front(2.77),
            &[
                hole(Kind::Glazed, &[7.76], 0.48, [0.0, 2.15]),
                sash(&[2.02, 5.44], 0.46, [0.65, 2.75]),
                sash(&[2.61], 0.46, [4.5, 6.45]),
            ],
        ),
        (On::Front(2.3), &[sash(&[12.29], 0.46, [0.65, 2.75])]),
        (
            On::Back(20.18),
            &[
                sash(&[1.61, 4.21, 12.75], 0.46, [0.65, 2.75]),
                sash(&[1.61, 4.21, 12.75], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Left(0.31),
            &[
                sash(&[4.22, 12.93, 15.83, 18.73], 0.46, [0.65, 2.75]),
                sash(&[4.22, 12.93, 15.83, 18.73], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[7.61, 10.02], 0.46, [0.65, 2.75]),
                sash(&[7.61, 10.02], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Right(14.0),
            &[
                sash(&[4.22, 7.12, 10.02, 12.93, 15.83, 18.73], 0.46, [0.65, 2.75]),
                sash(&[4.22, 7.12, 10.02, 12.93, 15.83, 18.73], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Back(28.26),
            &[
                hole(Kind::Glazed, &[10.15], 0.45, [0.0, 2.1]),
                sash(&[7.21], 0.46, [0.65, 2.75]),
                sash(&[7.21, 10.15], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Left(5.74),
            &[
                sash(&[21.53, 24.22, 26.91], 0.46, [0.65, 2.75]),
                sash(&[21.53, 24.22, 26.91], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Right(11.62),
            &[
                sash(&[21.53, 24.22, 26.91], 0.46, [0.65, 2.75]),
                sash(&[21.53, 24.22, 26.91], 0.46, [4.5, 6.45]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.0, 0.0, 13.6, 2.77],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[
                [5.3, 0.3],
                [7.25, 0.3],
                [9.35, 0.3],
                [10.63, 0.3],
                [13.3, 0.3],
                [5.3, 2.67],
                [13.3, 2.67],
            ],
            rails: &[
                &[[5.5, 0.3], [7.05, 0.3]],
                &[[9.55, 0.3], [10.43, 0.3]],
                &[[10.83, 0.3], [13.1, 0.3]],
                &[[5.3, 0.5], [5.3, 2.47]],
                &[[13.3, 0.5], [13.3, 2.47]],
            ],
            steps: &[([8.3, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.35, 28.26, 10.95, 29.36],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[9.41, 28.31], [9.41, 29.30], [10.89, 29.30], [10.89, 28.31]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 3.9],
            half: [0.5, 0.4],
            top: 15.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.2, 12.0],
            half: [0.5, 0.4],
            top: 14.0,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.3, -1.5], [8.3, -17.15]], 1.4)],
        shrubs: &[([12.1, -2.2], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[
            [-644.0, 54.5, 3.0, 16.0],
            [-637.0, 61.5, 1.5, 16.7],
            [-623.5, 98.5, 2.0, 11.8],
            [-629.0, 81.5, 3.0, 5.5],
        ],
        lot: &[
            [-646.1, 51.5],
            [-655.7, 57.0],
            [-642.7, 85.3],
            [-632.0, 107.7],
            [-620.5, 104.4],
            [-639.4, 48.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_976",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.1, 2.77, 9.5, 20.18],
        }, // hall
        Section {
            level: 0,
            plan: [0.31, 2.77, 7.1, 8.35],
        }, // living
        Section {
            level: 0,
            plan: [0.31, 8.35, 7.1, 13.61],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.31, 13.61, 7.1, 15.17],
        }, // bath
        Section {
            level: 0,
            plan: [0.31, 15.17, 7.1, 20.18],
        }, // bed
        Section {
            level: 0,
            plan: [9.5, 2.77, 14.0, 8.35],
        }, // living
        Section {
            level: 0,
            plan: [9.5, 8.35, 14.0, 13.61],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.5, 13.61, 14.0, 15.17],
        }, // bath
        Section {
            level: 0,
            plan: [9.5, 15.17, 14.0, 20.18],
        }, // bed
        Section {
            level: 0,
            plan: [5.74, 20.18, 11.62, 28.26],
        }, // bed
        Section {
            level: 1,
            plan: [7.1, 2.77, 9.5, 17.98],
        }, // landing
        Section {
            level: 1,
            plan: [0.31, 2.77, 7.1, 8.35],
        }, // living
        Section {
            level: 1,
            plan: [0.31, 8.35, 7.1, 13.61],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.31, 13.61, 7.1, 15.17],
        }, // bath
        Section {
            level: 1,
            plan: [0.31, 15.17, 7.1, 20.18],
        }, // bed
        Section {
            level: 1,
            plan: [9.5, 2.77, 14.0, 8.35],
        }, // living
        Section {
            level: 1,
            plan: [9.5, 8.35, 14.0, 13.61],
        }, // kitchen
        Section {
            level: 1,
            plan: [9.5, 13.61, 14.0, 15.17],
        }, // bath
        Section {
            level: 1,
            plan: [9.5, 15.17, 14.0, 20.18],
        }, // bed
        Section {
            level: 1,
            plan: [5.74, 20.18, 11.62, 28.26],
        }, // bed
        Section {
            level: 1,
            plan: [7.1, 17.98, 9.5, 20.18],
        }, // store
        Section {
            level: 0,
            plan: [8.4, 2.3, 13.6, 2.77],
        }, // nook
        Section {
            level: 1,
            plan: [8.4, 2.3, 13.6, 2.77],
        }, // nook
        Section {
            level: 0,
            plan: [0.0, 7.0, 0.31, 12.1],
        }, // nook
        Section {
            level: 1,
            plan: [0.0, 7.0, 0.31, 12.1],
        }, // nook
    ],
};
