//! 1283 Adams St: the Stembridge Center for Student Success of Mercer University, once a centre for senior citizens: red brick wings with flat roofs beside a portico of four white columns under a pediment.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0050"],
    address: "1283 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white bands, windows, portico, columns on brick pedestals, pediment with its half-round vent, beds and the dark sign",
            known: Known::Seen,
            from: "Photo of 2020 on the university's site, looked at only",
        },
        Evidence {
            what: "The back and the sides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The place of the sign on the lawn",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: the university names the offices of its bursar, registrar and advisers, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1296.8, 1513.6));

pub static HOME: Home = Home {
    at: [-1283.31, 1528.04, -91.4],
    floor: 33.53,
    coat: Coat {
        wall: C(0x9c4d3b),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf3f2ee),
        shutter: C(0x2a302e),
        roof: C(0x5d5450),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 3.5, 9.6, 23.7], 6.9, 0.12, Crown::Flat(0.0)),
        Part::new([9.6, 5.1, 19.5, 23.7], 6.95, 0.35, Crown::Deep(9.0)),
        Part::new([19.5, 3.5, 29.3, 23.7], 6.88, 0.12, Crown::Flat(0.0)),
        Part::new([29.3, 5.1, 35.5, 21.7], 6.84, 0.12, Crown::Flat(0.0)),
        Part::new([35.5, 5.5, 40.0, 11.8], 3.8, 0.12, Crown::Flat(0.0)),
    ],
    // The dark sign with its orange letters.
    lumps: &[
        ([20.6, -5.2, 22.4, -5.05], -0.75, 1.0, C(0x17181a)),
        ([20.8, -5.24, 22.2, -5.2], 0.0, 0.7, C(0xd8743a)),
    ],
    walls: &[
        (
            On::Front(3.5),
            &[
                sash(&[1.6, 4.8, 8.0], 0.46, [0.65, 2.75])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[1.6, 4.8, 8.0], 0.46, [4.2, 6.15])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Back(23.7),
            &[
                sash(&[1.6, 4.8, 8.0], 0.46, [0.65, 2.75])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[1.6, 4.8, 8.0], 0.46, [4.2, 6.15])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.94, 7.83, 10.71, 13.6, 16.49, 19.37, 22.26], 0.46, [0.65, 2.75])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[4.94, 7.83, 10.71, 13.6, 16.49, 19.37, 22.26], 0.46, [4.2, 6.15])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Right(9.6),
            &[sash(&[4.2], 0.46, [0.65, 2.75]).panes([3, 3]).head(Head::Keyed)],
        ),
        (
            On::Front(5.1),
            &[
                hole(Kind::Glazed, &[14.5], 0.48, [0.0, 2.15]),
                sash(&[11.25, 17.85], 0.46, [0.65, 2.75])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[14.55], 0.36, [7.3, 8.08]).panes([3, 3]),
            ],
        ),
        (
            On::Back(23.7),
            &[
                hole(Kind::Glazed, &[14.55], 0.45, [0.0, 2.1]),
                sash(&[11.25, 17.85], 0.46, [0.65, 2.75])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[11.25, 14.55, 17.85], 0.46, [4.23, 6.18])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[14.55], 0.36, [7.3, 8.08]).panes([3, 3]),
            ],
        ),
        (
            On::Front(3.5),
            &[
                sash(&[21.13, 24.4, 27.67], 0.46, [0.65, 2.55])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[21.13, 24.4, 27.67], 0.46, [4.19, 5.94])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Back(23.7),
            &[
                sash(&[21.13, 24.4, 27.67], 0.46, [0.65, 2.55])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[21.13, 24.4, 27.67], 0.46, [4.19, 5.94])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Left(19.5),
            &[sash(&[4.2], 0.46, [0.65, 2.55]).panes([3, 3]).head(Head::Keyed)],
        ),
        (
            On::Right(29.3),
            &[
                sash(&[4.2, 22.7], 0.46, [0.65, 2.55]).panes([3, 3]).head(Head::Keyed),
                sash(&[4.2, 22.7], 0.46, [4.19, 5.94]).panes([3, 3]).head(Head::Keyed),
            ],
        ),
        (
            On::Front(5.1),
            &[
                sash(&[30.85, 33.95], 0.46, [0.65, 2.55])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[30.85, 33.95], 0.46, [4.17, 5.92])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Back(21.7),
            &[
                sash(&[30.85, 33.95], 0.46, [0.65, 2.55])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[30.85, 33.95], 0.46, [4.17, 5.92])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Right(35.5),
            &[
                sash(&[13.37, 16.7, 20.03], 0.46, [0.65, 2.55])
                    .panes([3, 3])
                    .head(Head::Keyed),
                sash(&[6.76, 10.08, 13.4, 16.72, 20.04], 0.46, [4.17, 5.92])
                    .panes([3, 3])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Front(5.5),
            &[sash(&[37.75], 0.46, [0.65, 2.75]).panes([3, 3]).head(Head::Keyed)],
        ),
        (
            On::Back(11.8),
            &[sash(&[37.75], 0.46, [0.65, 2.75]).panes([3, 3]).head(Head::Keyed)],
        ),
        (
            On::Right(40.0),
            &[sash(&[7.08, 10.23], 0.46, [0.65, 2.75]).panes([3, 3]).head(Head::Keyed)],
        ),
    ],
    porches: &[
        Porch {
            deck: [9.6, 0.0, 19.5, 5.1],
            y: [-0.06, 6.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(9.0),
            post: Post::Raised(0.34, 1.3),
            posts: &[
                [9.93, 0.3],
                [13.0, 0.3],
                [16.1, 0.3],
                [19.17, 0.3],
                [9.93, 2.65],
                [9.93, 5.0],
                [19.17, 2.65],
                [19.17, 5.0],
            ],
            steps: &[([14.5, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.75, 23.7, 15.35, 24.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.55, 24.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[0.0, 25.2], [30.0, 25.2], [30.0, 30.0], [0.0, 30.0]])],
        paths: &[
            (Mat::Concrete, &[[14.5, -1.5], [14.5, -15.4]], 2.6),
            (Mat::WhitePaint, &[[0.4, 29.8], [0.4, 25.4]], 0.1),
            (Mat::WhitePaint, &[[3.05, 29.8], [3.05, 25.4]], 0.1),
            (Mat::WhitePaint, &[[5.71, 29.8], [5.71, 25.4]], 0.1),
            (Mat::WhitePaint, &[[8.36, 29.8], [8.36, 25.4]], 0.1),
            (Mat::WhitePaint, &[[11.02, 29.8], [11.02, 25.4]], 0.1),
            (Mat::WhitePaint, &[[13.67, 29.8], [13.67, 25.4]], 0.1),
            (Mat::WhitePaint, &[[16.33, 29.8], [16.33, 25.4]], 0.1),
            (Mat::WhitePaint, &[[18.98, 29.8], [18.98, 25.4]], 0.1),
            (Mat::WhitePaint, &[[21.64, 29.8], [21.64, 25.4]], 0.1),
            (Mat::WhitePaint, &[[24.29, 29.8], [24.29, 25.4]], 0.1),
            (Mat::WhitePaint, &[[26.95, 29.8], [26.95, 25.4]], 0.1),
            (Mat::WhitePaint, &[[29.6, 29.8], [29.6, 25.4]], 0.1),
        ],
        shrubs: &[
            ([1.5, 2.2], 0.45, 0.8, Mat::DarkLeaf),
            ([3.5, 2.2], 0.45, 0.8, Mat::DarkLeaf),
            ([5.5, 2.2], 0.45, 0.8, Mat::DarkLeaf),
            ([8.2, 2.0], 0.6, 2.2, Mat::DarkLeaf),
            ([21.0, 2.2], 0.6, 2.2, Mat::DarkLeaf),
            ([23.4, 2.2], 0.45, 0.8, Mat::DarkLeaf),
            ([25.4, 2.2], 0.45, 0.8, Mat::DarkLeaf),
            ([27.6, 2.2], 0.45, 0.8, Mat::DarkLeaf),
        ],
        trees: &[[-1338.0, 1470.0, 5.0, 10.9], [-1331.5, 1472.0, 7.0, 9.7]],
        lot: &[
            [-1322.8, 1470.7],
            [-1322.8, 1468.8],
            [-1353.8, 1468.1],
            [-1353.7, 1484.0],
            [-1314.3, 1483.7],
            [-1314.8, 1470.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "adams_st_1283",
    storeys: &[[0.0, 3.37], [3.72, 6.42]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [13.3, 5.1, 15.7, 23.7],
        }, // hall
        Section {
            level: 0,
            plan: [9.6, 5.1, 13.3, 11.85],
        }, // waiting
        Section {
            level: 0,
            plan: [9.6, 11.85, 13.3, 16.54],
        }, // office
        Section {
            level: 0,
            plan: [9.6, 16.54, 13.3, 21.24],
        }, // office
        Section {
            level: 0,
            plan: [9.6, 21.24, 13.3, 23.7],
        }, // half
        Section {
            level: 0,
            plan: [15.7, 5.1, 19.5, 10.66],
        }, // waiting
        Section {
            level: 0,
            plan: [15.7, 10.66, 19.5, 14.52],
        }, // office
        Section {
            level: 0,
            plan: [15.7, 14.52, 19.5, 18.39],
        }, // office
        Section {
            level: 0,
            plan: [15.7, 18.39, 19.5, 23.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [19.5, 3.5, 29.3, 8.5],
        }, // office
        Section {
            level: 0,
            plan: [19.5, 8.5, 29.3, 14.6],
        }, // meeting
        Section {
            level: 0,
            plan: [19.5, 14.6, 29.3, 18.7],
        }, // office
        Section {
            level: 0,
            plan: [19.5, 18.7, 29.3, 23.7],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 3.5, 9.6, 8.5],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 8.5, 9.6, 12.6],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 12.6, 9.6, 18.7],
        }, // meeting
        Section {
            level: 0,
            plan: [0.0, 18.7, 9.6, 23.7],
        }, // office
        Section {
            level: 0,
            plan: [29.3, 5.1, 35.5, 11.42],
        }, // office
        Section {
            level: 0,
            plan: [29.3, 11.42, 35.5, 17.75],
        }, // office
        Section {
            level: 0,
            plan: [29.3, 17.75, 35.5, 21.7],
        }, // store
        Section {
            level: 0,
            plan: [35.5, 5.5, 40.0, 11.8],
        }, // store
        Section {
            level: 1,
            plan: [13.3, 5.1, 15.7, 21.5],
        }, // landing
        Section {
            level: 1,
            plan: [9.6, 5.1, 13.3, 10.23],
        }, // office
        Section {
            level: 1,
            plan: [9.6, 10.23, 13.3, 15.36],
        }, // office
        Section {
            level: 1,
            plan: [9.6, 15.36, 13.3, 20.49],
        }, // office
        Section {
            level: 1,
            plan: [9.6, 20.49, 13.3, 23.7],
        }, // store
        Section {
            level: 1,
            plan: [15.7, 5.1, 19.5, 10.28],
        }, // office
        Section {
            level: 1,
            plan: [15.7, 10.28, 19.5, 17.74],
        }, // meeting
        Section {
            level: 1,
            plan: [15.7, 17.74, 19.5, 20.46],
        }, // half
        Section {
            level: 1,
            plan: [15.7, 20.46, 19.5, 23.7],
        }, // store
        Section {
            level: 1,
            plan: [19.5, 3.5, 29.3, 8.55],
        }, // office
        Section {
            level: 1,
            plan: [19.5, 8.55, 29.3, 14.25],
        }, // office
        Section {
            level: 1,
            plan: [19.5, 14.25, 29.3, 18.65],
        }, // office
        Section {
            level: 1,
            plan: [19.5, 18.65, 29.3, 23.7],
        }, // office
        Section {
            level: 1,
            plan: [0.0, 3.5, 9.6, 8.55],
        }, // office
        Section {
            level: 1,
            plan: [0.0, 8.55, 9.6, 14.25],
        }, // office
        Section {
            level: 1,
            plan: [0.0, 14.25, 9.6, 18.65],
        }, // office
        Section {
            level: 1,
            plan: [0.0, 18.65, 9.6, 23.7],
        }, // office
        Section {
            level: 1,
            plan: [29.3, 5.1, 35.5, 10.73],
        }, // office
        Section {
            level: 1,
            plan: [29.3, 10.73, 35.5, 16.02],
        }, // office
        Section {
            level: 1,
            plan: [29.3, 16.02, 35.5, 21.7],
        }, // store
        Section {
            level: 1,
            plan: [13.3, 21.5, 15.7, 23.7],
        }, // half
    ],
};
