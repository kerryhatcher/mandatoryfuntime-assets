//! 1081 Bond Street: a narrow house of 1911 in taupe with a slatted window under a white cornice, a dormer of two windows, and a porch under a cloth awning in grey and white stripes.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0187"],
    address: "1081 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Walls, cornice, slatted window, dormer, brick chimney, porch, columns, rail, striped awning, steps with rails, brick piers with an iron fence, clipped hedges, walk",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "White porch roof, white roof behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-911.4, -137.9));

pub static HOME: Home = Home {
    at: [-913.01, -125.96, -14.2],
    floor: 35.62,
    coat: Coat {
        wall: C(0xb0a391),
        boards: Some(0.14),
        base: C(0xe9e5da),
        trim: C(0xf3f1ea),
        shutter: C(0x2a302e),
        roof: C(0x6d7276),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 3.9, 8.1, 18.7], 7.2, 0.35, Crown::Hip(10.0)),
        Part::new([1.8, 18.7, 8.1, 23.6], 3.0, 0.35, Crown::Shed(On::Front(0.0), 3.9)),
        Part::new([2.9, 5.0, 5.3, 8.0], 9.3, 0.2, Crown::Hip(9.9)).on(7.8),
    ],
    awnings: &[
        Awning {
            on: On::Front(-0.72),
            span: [0.10, 0.54],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [0.54, 0.98],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [0.98, 1.42],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [1.42, 1.86],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [1.86, 2.30],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [2.30, 2.74],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [2.74, 3.18],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [3.18, 3.62],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [3.62, 4.06],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [4.06, 4.50],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [4.50, 4.94],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [4.94, 5.38],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [5.38, 5.82],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [5.82, 6.26],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [6.26, 6.70],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [6.70, 7.14],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
        Awning {
            on: On::Front(-0.72),
            span: [7.14, 7.58],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0xf0eee8),
        },
        Awning {
            on: On::Front(-0.72),
            span: [7.58, 8.02],
            top: 3.2,
            down: 0.7,
            out: 0.7,
            edge: 0.2,
            ink: C(0x8d9290),
        },
    ],
    walls: &[
        (On::Front(3.9), &[hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.7),
            &[
                sash(&[0.8], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.35, 4.05, 6.75], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[5.38, 8.34, 11.3, 14.26, 17.22], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.38, 8.34, 11.3, 14.26, 17.22], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Right(8.1),
            &[
                sash(&[5.38, 8.34, 11.3, 14.26, 17.22], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.38, 8.34, 11.3, 14.26, 17.22], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Back(23.6),
            &[
                hole(Kind::Glazed, &[6.52], 0.45, [0.0, 2.1]),
                sash(&[3.38], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.8),
            &[sash(&[19.93, 22.38], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Right(8.1),
            &[sash(&[19.93, 22.38], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Front(3.9),
            &[
                sash(&[5.6], 0.7, [0.3, 2.5]),
                hole(Kind::Louvre, &[4.05], 0.9, [4.9, 5.7]),
            ],
        ),
        (On::Front(5.0), &[sash(&[3.6, 4.6], 0.32, [8.3, 9.1])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.7, 8.1, 3.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [0.3, -0.4],
                [2.8, -0.4],
                [5.3, -0.4],
                [7.8, -0.4],
                [0.3, 1.7],
                [0.3, 3.8],
                [7.8, 1.7],
                [7.8, 3.8],
            ],
            rails: &[
                &[[3.0, -0.4], [5.1, -0.4]],
                &[[5.5, -0.4], [7.6, -0.4]],
                &[[0.3, -0.2], [0.3, 1.5]],
                &[[0.3, 1.9], [0.3, 3.6]],
                &[[7.8, -0.2], [7.8, 1.5]],
                &[[7.8, 1.9], [7.8, 3.6]],
            ],
            steps: &[([1.6, -0.7], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.72, 23.6, 7.32, 24.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.52, 24.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.6, 6.0],
        half: [0.5, 0.4],
        top: 11.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[1.6, -2.2], [1.6, -6.1]], 1.4)],
        shrubs: &[
            ([3.6, -2.6], 0.6, 0.8, Mat::DarkLeaf),
            ([4.8, -2.6], 0.6, 0.8, Mat::DarkLeaf),
            ([6.0, -2.6], 0.6, 0.8, Mat::DarkLeaf),
            ([7.2, -2.6], 0.6, 0.8, Mat::DarkLeaf),
        ],
        lot: &[[-914.2, -158.8], [-923.3, -158.8], [-913.3, -123.6], [-904.1, -123.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "bond_st_1081",
    storeys: &[[0.0, 3.55], [3.9, 6.6]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 3.9, 3.15, 18.7],
        }, // hall
        Section {
            level: 0,
            plan: [3.15, 3.9, 8.1, 7.67],
        }, // living
        Section {
            level: 0,
            plan: [3.15, 7.67, 8.1, 10.61],
        }, // dining
        Section {
            level: 0,
            plan: [3.15, 10.61, 8.1, 14.91],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.15, 14.91, 8.1, 16.53],
        }, // study
        Section {
            level: 0,
            plan: [3.15, 16.53, 8.1, 18.7],
        }, // half
        Section {
            level: 1,
            plan: [0.0, 3.9, 3.15, 16.5],
        }, // landing
        Section {
            level: 1,
            plan: [3.15, 3.9, 8.1, 7.51],
        }, // bed
        Section {
            level: 1,
            plan: [3.15, 7.51, 8.1, 10.62],
        }, // bed
        Section {
            level: 1,
            plan: [3.15, 10.62, 8.1, 14.93],
        }, // bed
        Section {
            level: 1,
            plan: [3.15, 14.93, 8.1, 16.56],
        }, // bath
        Section {
            level: 1,
            plan: [3.15, 16.56, 8.1, 18.7],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 16.5, 3.15, 18.7],
        }, // bath
    ],
};
