//! 437 Orange St: a weathered blue-grey house of 1870 with a gable to the street that has a dark slatted vent, a porch on white posts, a white picket fence and two tall narrow cypresses.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0251"],
    address: "437 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards with peeling paint, gable with its vent, window with shutters, porch, posts, rail, picket fence, two cypresses, drive of cobbles",
            known: Known::Seen,
            from: "Street picture of November 2021, looked at only",
        },
        Evidence {
            what: "Low pale roof along the left side, concrete pad behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and one bath, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-852.0, 266.8));

pub static HOME: Home = Home {
    at: [-840.50, 269.54, -106.4],
    floor: 28.12,
    coat: Coat {
        wall: C(0x8492a6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xeceae3),
        shutter: C(0x7486a2),
        roof: C(0xa58d76),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.95, 9.9, 14.9], 6.2, 0.35, Crown::Hip(9.9)),
        Part::new([1.4, 14.9, 9.9, 19.8], 3.2, 0.35, Crown::Deep(4.8)),
        Part::new([0.3, 19.8, 6.3, 24.8], 2.2, 0.35, Crown::Shed(On::Front(0.0), 3.0)),
        Part::new([3.9, 2.85, 9.95, 8.6], 6.2, 0.35, Crown::Deep(9.6)).on(5.8),
    ],
    walls: &[
        (On::Front(2.95), &[hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.9),
            &[sash(&[1.65, 4.95, 8.25], 0.46, [3.85, 5.6]).panes([2, 2])],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.44, 7.43, 10.42, 13.41], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[4.44, 7.43, 10.42, 13.41], 0.46, [3.85, 5.6]).panes([2, 2]),
            ],
        ),
        (
            On::Right(9.9),
            &[
                sash(&[4.44, 7.43, 10.42, 13.41], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[4.44, 7.43, 10.42, 13.41], 0.46, [3.85, 5.6]).panes([2, 2]),
            ],
        ),
        (On::Back(19.8), &[sash(&[8.05], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Left(1.4),
            &[sash(&[16.12, 18.57], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (
            On::Right(9.9),
            &[sash(&[16.12, 18.57], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (
            On::Back(24.8),
            &[
                hole(Kind::Glazed, &[4.8], 0.45, [0.0, 2.1]),
                sash(&[1.8], 0.42, [0.65, 1.85]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.3),
            &[sash(&[21.05, 23.55], 0.42, [0.65, 1.85]).panes([2, 2])],
        ),
        (
            On::Right(6.3),
            &[sash(&[21.05, 23.55], 0.42, [0.65, 1.85]).panes([2, 2])],
        ),
        (On::Front(2.95), &[sash(&[6.2, 8.4], 0.46, [0.3, 2.5]).panes([2, 2])]),
        (
            On::Front(2.85),
            &[
                sash(&[6.9], 0.5, [3.95, 5.7]).panes([2, 2]).shutters(),
                hole(Kind::Louvre, &[6.9], 0.36, [6.8, 7.7]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.2, 0.0, 9.9, 2.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.11),
            posts: &[
                [1.5, 0.3],
                [2.35, 0.3],
                [4.45, 0.3],
                [6.9, 0.3],
                [9.6, 0.3],
                [1.5, 2.85],
                [9.6, 2.85],
            ],
            rails: &[
                &[[1.7, 0.3], [2.15, 0.3]],
                &[[4.65, 0.3], [6.7, 0.3]],
                &[[7.1, 0.3], [9.4, 0.3]],
                &[[1.5, 0.5], [1.5, 2.65]],
                &[[9.6, 0.5], [9.6, 2.65]],
            ],
            steps: &[([3.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.0, 24.8, 5.6, 25.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.8, 25.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.4, 13.0],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.0, 10.2],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.4, -1.5], [3.4, -5.15]], 1.4)],
        shrubs: &[
            ([4.8, -1.6], 0.5, 6.5, Mat::DarkLeaf),
            ([9.2, -1.6], 0.5, 6.5, Mat::DarkLeaf),
            ([6.2, -1.0], 0.6, 0.9, Mat::DarkLeaf),
            ([7.6, -1.0], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-881.0, 277.5, 2.5, 16.7],
            [-883.0, 274.0, 3.0, 15.6],
            [-868.0, 267.5, 4.5, 13.2],
            [-877.5, 270.5, 3.5, 3.7],
        ],
        lot: &[[-838.5, 256.0], [-890.8, 269.3], [-887.5, 282.1], [-835.3, 267.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_437",
    storeys: &[[0.0, 3.05], [3.4, 5.77]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 2.95, 4.15, 14.9],
        }, // hall
        Section {
            level: 0,
            plan: [4.15, 2.95, 9.9, 8.12],
        }, // living
        Section {
            level: 0,
            plan: [4.15, 8.12, 9.9, 11.54],
        }, // dining
        Section {
            level: 0,
            plan: [4.15, 11.54, 9.9, 14.9],
        }, // study
        Section {
            level: 0,
            plan: [3.7, 14.9, 9.9, 19.8],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.4, 14.9, 3.7, 19.8],
        }, // laundry
        Section {
            level: 1,
            plan: [0.0, 2.95, 4.15, 12.7],
        }, // landing
        Section {
            level: 1,
            plan: [4.15, 2.95, 9.9, 6.73],
        }, // bed
        Section {
            level: 1,
            plan: [4.15, 6.73, 9.9, 11.07],
        }, // bed
        Section {
            level: 1,
            plan: [4.15, 11.07, 9.9, 14.9],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 12.7, 4.15, 14.9],
        }, // bath
    ],
};
