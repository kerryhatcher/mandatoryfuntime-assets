//! 305 Orange St: a white house of about 1870 in the Greek style, with a gable like a temple that has a round window in it, three shuttered windows, a porch on square columns and a low wing to its right.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0014"],
    address: "305 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, gable with its round window, black shutters, porch, square columns, white door with a fan of glass and side lights, brick steps, wing, chimneys, low brick wall with planters, walk, shrubs, narrow evergreens",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: listings tell of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-935.1, -7.0));

pub static HOME: Home = Home {
    at: [-921.46, -3.44, -106.6],
    floor: 41.88,
    coat: Coat {
        wall: C(0xf1f0eb),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf8f7f3),
        shutter: C(0x22262a),
        roof: C(0x8d8f90),
        door: C(0xf2f1ec),
    },
    parts: &[
        Part::new([0.0, 2.7, 9.9, 15.4], 6.6, 0.35, Crown::Deep(9.6)),
        Part::new([1.1, 15.4, 9.9, 21.3], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([9.9, 9.0, 15.8, 14.6], 3.3, 0.35, Crown::Wide(5.2)),
        Part::new([9.9, 14.6, 14.0, 21.8], 2.4, 0.35, Crown::Shed(On::Front(0.0), 3.3)),
    ],
    walls: &[
        (On::Front(2.7), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (On::Back(15.4), &[sash(&[4.95], 0.36, [6.95, 8.05]).panes([3, 3])]),
        (
            On::Left(0.0),
            &[
                sash(&[4.29, 7.46, 10.64, 13.81], 0.46, [0.65, 2.55]).panes([3, 3]),
                sash(&[4.29, 7.46, 10.64, 13.81], 0.46, [4.05, 5.8]).panes([3, 3]),
            ],
        ),
        (
            On::Right(9.9),
            &[
                sash(&[4.25, 7.35], 0.46, [0.65, 2.55]).panes([3, 3]),
                sash(&[4.29, 7.46, 10.64, 13.81], 0.46, [4.05, 5.8]).panes([3, 3]),
            ],
        ),
        (
            On::Back(21.3),
            &[sash(&[2.57, 5.5, 8.43], 0.46, [0.65, 2.55]).panes([3, 3])],
        ),
        (
            On::Left(1.1),
            &[sash(&[16.88, 19.83], 0.46, [0.65, 2.55]).panes([3, 3])],
        ),
        (On::Back(14.6), &[sash(&[14.85], 0.46, [0.65, 2.55]).panes([3, 3])]),
        (
            On::Right(15.8),
            &[
                sash(&[10.4, 13.2], 0.46, [0.65, 2.55]).panes([3, 3]),
                sash(&[11.8], 0.36, [3.65, 4.35]).panes([3, 3]),
            ],
        ),
        (On::Back(21.8), &[hole(Kind::Glazed, &[11.95], 0.45, [0.0, 2.1])]),
        (
            On::Right(14.0),
            &[sash(&[16.4, 20.0], 0.42, [0.65, 2.05]).panes([3, 3])],
        ),
        (
            On::Front(2.7),
            &[
                sash(&[2.0, 4.6], 0.5, [0.2, 2.6]).panes([3, 3]),
                sash(&[1.8, 5.0, 8.1], 0.48, [4.0, 5.8]).panes([3, 3]).shutters(),
                hole(Kind::Arched(1), &[4.95], 0.32, [7.7, 7.75]),
            ],
        ),
        (
            On::Front(9.0),
            &[sash(&[11.6, 14.0], 0.45, [0.6, 2.4]).panes([3, 3]).shutters()],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 9.9, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.15),
            posts: &[[0.3, 0.3], [3.4, 0.3], [6.5, 0.3], [9.6, 0.3], [0.3, 2.6], [9.6, 2.6]],
            rails: &[
                &[[0.5, 0.3], [3.2, 0.3]],
                &[[3.6, 0.3], [6.3, 0.3]],
                &[[0.3, 0.5], [0.3, 2.4]],
                &[[9.6, 0.5], [9.6, 2.4]],
            ],
            steps: &[([7.6, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.15, 21.8, 12.75, 22.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.95, 22.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.7, 9.2],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0xa4543c),
        },
        Stack {
            at: [14.8, 11.8],
            half: [0.5, 0.4],
            top: 6.8,
            ink: C(0xa4543c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.5], [7.6, -6.4]], 1.4)],
        shrubs: &[
            ([1.0, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([2.4, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([3.8, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([5.2, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([10.4, -0.9], 0.5, 0.9, Mat::DarkLeaf),
            ([12.4, 8.0], 0.5, 2.6, Mat::DarkLeaf),
            ([14.2, 8.0], 0.5, 2.6, Mat::DarkLeaf),
        ],
        trees: &[[-952.5, 3.0, 5.0, 14.6], [-927.5, -17.5, 3.5, 12.1]],
        lot: &[
            [-921.9, -19.5],
            [-961.0, -8.2],
            [-961.9, -4.1],
            [-958.4, 7.2],
            [-917.3, -4.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_305",
    storeys: &[[0.0, 2.85], [3.2, 5.95]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.4, 2.7, 9.9, 15.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.7, 6.4, 8.54],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 8.54, 6.4, 13.14],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 13.14, 6.4, 15.4],
        }, // half
        Section {
            level: 0,
            plan: [3.4, 15.4, 9.9, 21.3],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.1, 15.4, 3.4, 21.3],
        }, // laundry
        Section {
            level: 0,
            plan: [9.9, 9.0, 15.8, 14.6],
        }, // study
        Section {
            level: 1,
            plan: [6.4, 2.7, 9.9, 13.15],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 2.7, 6.4, 6.28],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 6.28, 6.4, 9.85],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 9.85, 6.4, 11.82],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 11.82, 6.4, 15.4],
        }, // bed
        Section {
            level: 1,
            plan: [6.4, 13.15, 9.9, 15.4],
        }, // bath
    ],
};
