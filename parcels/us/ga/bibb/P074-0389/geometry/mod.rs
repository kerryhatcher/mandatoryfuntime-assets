//! 1119 Adams St: a house of 1870 in deep blue-grey boards, five windows wide, with pairs of slim posts on brick piers, a red door, broad brick steps and a walk of bricks laid in a herringbone.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0389"],
    address: "1119 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, porch, piers, posts, rail, steps, iron rails, door, windows, walk, back wing, windows of the back, pavilion and patio",
            known: Known::Seen,
            from: "Photos of a sales listing, looked at only",
        },
        Evidence {
            what: "Pine floors, a brick chimney in the middle, a navy and white kitchen, a stair with black balusters, a laundry, bedrooms and a grey bath with a free-standing tub",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show most of the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1291.3, 1302.1));

pub static HOME: Home = Home {
    at: [-1282.68, 1307.90, -90.8],
    floor: 29.10,
    coat: Coat {
        wall: C(0x5b6875),
        boards: Some(0.14),
        base: C(0x8e4c3b),
        trim: C(0xf4f2ed),
        shutter: C(0x2a302e),
        roof: C(0x4c5055),
        door: C(0xa3262e),
    },
    parts: &[
        Part::new([0.0, 1.95, 13.8, 13.2], 6.6, 0.35, Crown::Hip(8.8)).brackets(),
        Part::new([1.1, 13.2, 12.8, 17.3], 2.4, 0.35, Crown::Shed(On::Back(0.0), 3.5)),
        Part::new([1.1, 17.3, 6.9, 21.9], 2.4, 0.35, Crown::Deep(4.0)),
    ],
    walls: &[
        (On::Front(1.95), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.2),
            &[sash(&[1.73, 4.72, 8.62, 12.08], 0.46, [4.05, 5.8]).panes([2, 1])],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.36, 6.17, 8.98, 11.79], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.36, 6.17, 8.98, 11.79], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Right(13.8),
            &[
                sash(&[3.36, 6.17, 8.98, 11.79], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.36, 6.17, 8.98, 11.79], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Back(17.3),
            &[sash(&[8.38, 11.33], 0.42, [0.65, 2.05]).panes([2, 1])],
        ),
        (On::Left(1.1), &[sash(&[15.25], 0.42, [0.65, 2.05]).panes([2, 1])]),
        (On::Right(12.8), &[sash(&[15.25], 0.42, [0.65, 2.05]).panes([2, 1])]),
        (
            On::Back(21.9),
            &[
                hole(Kind::Glazed, &[5.45], 0.45, [0.0, 2.1]),
                sash(&[2.55], 0.42, [0.65, 2.05]).panes([2, 1]),
            ],
        ),
        (On::Left(1.1), &[sash(&[19.6], 0.42, [0.65, 2.05]).panes([2, 1])]),
        (On::Right(6.9), &[sash(&[19.6], 0.42, [0.65, 2.05]).panes([2, 1])]),
        (
            On::Front(1.95),
            &[
                sash(&[2.0, 4.3, 9.0, 11.6], 0.45, [0.45, 2.45]).panes([2, 1]),
                sash(&[2.0, 4.4, 6.9, 9.4, 11.8], 0.47, [4.0, 6.0]).panes([2, 1]),
                hole(Kind::Fixed([1, 3]), &[5.85, 7.35], 0.15, [0.3, 2.1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.6, -0.6, 13.2, 1.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.13, 1.0),
            posts: &[
                [0.9, -0.3],
                [3.9, -0.3],
                [5.55, -0.3],
                [7.65, -0.3],
                [9.9, -0.3],
                [12.9, -0.3],
                [0.9, 1.85],
                [12.9, 1.85],
            ],
            rails: &[
                &[[1.1, -0.3], [3.7, -0.3]],
                &[[4.1, -0.3], [5.35, -0.3]],
                &[[7.85, -0.3], [9.7, -0.3]],
                &[[10.1, -0.3], [12.7, -0.3]],
                &[[0.9, -0.1], [0.9, 1.65]],
                &[[12.9, -0.1], [12.9, 1.65]],
            ],
            steps: &[([6.6, -0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.65, 21.9, 6.25, 23.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.45, 23.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.4, 18.4, 13.2, 22.2],
            y: [-1.3, 1.2],
            beam: 0.25,
            over: 0.35,
            roof: Crown::Wide(2.4),
            post: Post::Square(0.11),
            posts: &[[9.7, 18.7], [12.9, 18.7], [9.7, 21.9], [12.9, 21.9]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [13.95, 8.0],
        half: [0.5, 0.4],
        top: 10.2,
        ink: C(0x9a4436),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Concrete, &[[7.2, 17.5], [13.4, 17.5], [13.4, 22.8], [7.2, 22.8]])],
        paths: &[(Mat::RedPaver, &[[6.6, -2.1], [6.6, -13.75]], 2.2)],
        shrubs: &[
            ([1.6, -1.6], 0.5, 0.8, Mat::DarkLeaf),
            ([2.8, -1.6], 0.5, 0.8, Mat::DarkLeaf),
            ([4.0, -1.6], 0.5, 0.8, Mat::DarkLeaf),
            ([9.2, -1.6], 0.5, 0.8, Mat::DarkLeaf),
            ([10.4, -1.6], 0.5, 0.8, Mat::DarkLeaf),
            ([11.6, -1.6], 0.5, 0.8, Mat::DarkLeaf),
            ([13.4, -1.8], 0.6, 1.0, Mat::DarkLeaf),
            ([-0.3, -1.8], 0.6, 1.1, Mat::DarkLeaf),
        ],
        fences: &[(&[[12.3, 31.1], [-0.7, 31.3]], 1.6, Fence::Boards)],
        walls: &[
            (&[[11.9, -1.8], [8.9, -1.8]], 0.3, 0.6, Mat::RedBrick),
            (&[[4.9, -1.7], [0.9, -1.7]], 0.3, 0.6, Mat::RedBrick),
        ],
        trees: &[[-1312.5, 1301.5, 2.5, 3.1]],
        lot: &[
            [-1278.2, 1294.0],
            [-1314.3, 1294.0],
            [-1314.4, 1309.4],
            [-1278.1, 1309.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "adams_st_1119",
    storeys: &[[0.0, 3.2], [3.55, 6.25]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 1.95, 7.8, 13.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 1.95, 5.4, 7.44],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 7.44, 5.4, 13.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.8, 1.95, 13.8, 7.42],
        }, // living
        Section {
            level: 0,
            plan: [7.8, 7.42, 13.8, 11.11],
        }, // study
        Section {
            level: 0,
            plan: [7.8, 11.11, 13.8, 13.2],
        }, // half
        Section {
            level: 1,
            plan: [5.4, 1.95, 7.8, 11.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 1.95, 5.4, 6.86],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 6.86, 5.4, 8.29],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 8.29, 5.4, 13.2],
        }, // bed
        Section {
            level: 1,
            plan: [7.8, 1.95, 13.8, 6.86],
        }, // bed
        Section {
            level: 1,
            plan: [7.8, 6.86, 13.8, 8.29],
        }, // bath
        Section {
            level: 1,
            plan: [7.8, 8.29, 13.8, 13.2],
        }, // bed
        Section {
            level: 1,
            plan: [5.4, 11.0, 7.8, 13.2],
        }, // bath
    ],
};
