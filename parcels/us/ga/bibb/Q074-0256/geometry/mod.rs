//! 468 Orange St: a low pale yellow house of 1860 with a gabled wing at its left that has a carved round and a window in three parts, a porch with a crossed rail and a dark pair of doors, all behind a white picket fence full of flowers.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0256"],
    address: "468 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, wing with its round ornament and window, porch, slim posts, crossed rail, dark double door, brick steps, picket fence with its gate, flowering shrubs, walk, drive",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "Large pale flat roof behind the ridge, white fence",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms, 3 baths, a carved stair in the entry with a view through to the back, and a large kitchen, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-793.9, 294.4));

pub static HOME: Home = Home {
    at: [-805.34, 291.04, 65.2],
    floor: 22.88,
    coat: Coat {
        wall: C(0xe9dfb4),
        boards: Some(0.14),
        base: C(0x9a5a44),
        trim: C(0xf7f5ee),
        shutter: C(0x2a302e),
        roof: C(0x8d9092),
        door: C(0x231f1e),
    },
    parts: &[
        Part::new(
            [0.6, 2.4, 12.6, 13.9],
            4.2,
            0.35,
            Crown::Deck([1.0, 7.4, 12.2, 13.5], 6.9),
        ),
        Part::new([0.8, 0.5, 4.8, 2.4], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([12.6, 10.7, 18.7, 17.3], 4.2, 0.35, Crown::Hip(5.4)),
        Part::new([0.6, 13.9, 11.7, 16.0], 3.6, 0.12, Crown::Flat(0.0)),
        Part::new([0.6, 0.4, 5.0, 6.0], 3.9, 0.3, Crown::Deep(6.2)).on(3.6),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15]),
                sash(&[6.1, 8.7, 11.3], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.6),
            &[sash(&[3.84, 6.71, 9.59, 12.46], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(12.6),
            &[sash(&[3.77, 6.5, 9.23], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Left(0.8), &[sash(&[1.45], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(4.8), &[sash(&[1.45], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Front(10.7),
            &[sash(&[14.12, 17.17], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Back(17.3),
            &[
                hole(Kind::Glazed, &[17.17], 0.45, [0.0, 2.1]),
                sash(&[14.12], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (On::Left(12.6), &[sash(&[15.6], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Right(18.7),
            &[sash(&[12.35, 15.65], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Back(16.0),
            &[sash(&[1.99, 4.76, 7.54, 10.31], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Left(0.6), &[sash(&[14.95], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(11.7), &[sash(&[14.95], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Front(0.5),
            &[sash(&[2.05, 2.8, 3.55], 0.33, [0.5, 2.7]).panes([1, 2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.8, 0.4, 12.6, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.7),
            post: Post::Square(0.07),
            posts: &[
                [5.1, 0.7],
                [6.35, 0.7],
                [8.45, 0.7],
                [9.9, 0.7],
                [12.3, 0.7],
                [12.3, 2.3],
            ],
            rails: &[
                &[[5.3, 0.7], [6.15, 0.7]],
                &[[8.65, 0.7], [9.7, 0.7]],
                &[[10.1, 0.7], [12.1, 0.7]],
                &[[12.3, 0.9], [12.3, 2.1]],
            ],
            steps: &[([7.4, 0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [16.37, 17.3, 17.97, 18.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([17.17, 18.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.4, 6.6],
        half: [0.5, 0.4],
        top: 8.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.4, -1.1], [7.4, -9.5]], 1.4)],
        shrubs: &[
            ([2.0, -4.6], 0.6, 1.0, Mat::DarkLeaf),
            ([3.4, -4.6], 0.5, 0.8, Mat::DarkLeaf),
            ([9.4, -4.6], 0.6, 1.0, Mat::DarkLeaf),
            ([10.8, -4.6], 0.6, 0.9, Mat::DarkLeaf),
            ([12.2, -4.6], 0.5, 0.8, Mat::DarkLeaf),
            ([11.4, -1.0], 0.9, 2.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-779.0, 289.0, 6.0, 21.8],
            [-755.0, 277.0, 4.5, 18.5],
            [-761.0, 271.0, 3.0, 5.1],
            [-792.0, 302.5, 1.5, 3.8],
        ],
        lot: &[[-759.6, 270.1], [-810.2, 291.9], [-804.5, 310.4], [-753.3, 278.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_468",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 2.4, 9.35, 13.9],
        }, // hall
        Section {
            level: 0,
            plan: [0.6, 2.4, 5.4, 6.03],
        }, // living
        Section {
            level: 0,
            plan: [0.6, 6.03, 5.4, 8.91],
        }, // bed
        Section {
            level: 0,
            plan: [0.6, 8.91, 5.4, 11.79],
        }, // bed
        Section {
            level: 0,
            plan: [0.6, 11.79, 5.4, 13.9],
        }, // bath
        Section {
            level: 0,
            plan: [9.35, 2.4, 12.6, 5.75],
        }, // dining
        Section {
            level: 0,
            plan: [9.35, 5.75, 12.6, 8.55],
        }, // bed
        Section {
            level: 0,
            plan: [9.35, 8.55, 12.6, 10.71],
        }, // bath
        Section {
            level: 0,
            plan: [9.35, 10.71, 12.6, 13.9],
        }, // bed
        Section {
            level: 0,
            plan: [12.6, 10.7, 18.7, 17.3],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.6, 13.9, 11.7, 16.0],
        }, // laundry
        Section {
            level: 0,
            plan: [0.8, 0.5, 4.8, 2.4],
        }, // store
    ],
};
