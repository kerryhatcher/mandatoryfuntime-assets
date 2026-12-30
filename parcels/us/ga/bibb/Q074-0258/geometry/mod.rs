//! 478 Orange St: a long white house of about 1855 at the corner of Magnolia Street, with its gable to the street, a half-round window in it, tall windows with black shutters and a small porch on square columns at its right.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0258"],
    address: "478 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with its half-round window, shutters, windows, small porch, dark door between lights, number, steps with iron rails, walk, crape myrtles, clipped shrubs, yellow kerb",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: listings tell of 4 bedrooms, 3 baths and floors of heart pine, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-786.3, 325.2));

pub static HOME: Home = Home {
    at: [-799.40, 324.26, 67.2],
    floor: 20.89,
    coat: Coat {
        wall: C(0xf0efea),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf8f7f2),
        shutter: C(0x1d2023),
        roof: C(0x9a958c),
        door: C(0x24221f),
    },
    parts: &[
        Part::new([0.0, 2.3, 9.5, 19.5], 7.2, 0.35, Crown::Deep(10.3)),
        Part::new([9.5, 11.5, 15.5, 19.5], 3.7, 0.35, Crown::Wide(5.9)),
        Part::new([0.0, 19.5, 5.2, 22.8], 3.0, 0.35, Crown::Shed(On::Front(0.0), 3.9)),
    ],
    walls: &[
        (On::Front(2.3), &[hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(19.5),
            &[
                sash(&[7.35], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[1.58, 4.75, 7.92], 0.46, [4.35, 6.3]).panes([3, 2]),
                sash(&[4.75], 0.36, [7.55, 8.65]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.73, 6.6, 9.47, 12.33, 15.2, 18.07], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[3.73, 6.6, 9.47, 12.33, 15.2, 18.07], 0.46, [4.35, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Right(9.5),
            &[
                sash(&[3.8, 6.8, 9.8], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[3.73, 6.6, 9.47, 12.33, 15.2, 18.07], 0.46, [4.35, 6.3]).panes([3, 2]),
            ],
        ),
        (
            On::Front(11.5),
            &[sash(&[11.0, 14.0], 0.46, [0.65, 2.75]).panes([3, 2]).shutters()],
        ),
        (On::Back(19.5), &[sash(&[11.0, 14.0], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Right(15.5),
            &[
                sash(&[12.83, 15.5, 18.17], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[15.5], 0.36, [4.05, 4.91]).panes([3, 2]),
            ],
        ),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[3.9], 0.45, [0.0, 2.1]),
                sash(&[1.3], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (On::Left(0.0), &[sash(&[21.15], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Right(5.2), &[sash(&[21.15], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Front(2.3),
            &[
                sash(&[1.8, 4.4], 0.48, [0.3, 2.7]).panes([3, 2]).shutters(),
                sash(&[1.8, 4.6, 7.4], 0.48, [4.0, 5.9]).panes([3, 2]).shutters(),
                hole(Kind::Arched(2), &[4.75], 0.5, [8.0, 8.05]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [5.8, 0.3, 9.0, 2.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[[6.1, 0.6], [8.7, 0.6], [6.1, 2.2], [8.7, 2.2]],
            rails: &[&[[6.1, 0.8], [6.1, 2.0]], &[[8.7, 0.8], [8.7, 2.0]]],
            steps: &[([7.4, 0.3], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.1, 22.8, 4.7, 23.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.9, 23.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.8, 12.7],
        half: [0.5, 0.4],
        top: 11.5,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Stone, &[[7.4, -1.2], [7.4, -5.85]], 1.4)],
        shrubs: &[
            ([1.0, 1.3], 0.6, 0.9, Mat::DarkLeaf),
            ([2.4, 1.3], 0.6, 0.9, Mat::DarkLeaf),
            ([3.8, 1.3], 0.6, 0.9, Mat::DarkLeaf),
            ([5.0, 1.2], 0.5, 0.8, Mat::DarkLeaf),
            ([10.2, 1.2], 0.8, 1.8, Mat::DarkLeaf),
        ],
        trees: &[[-775.0, 327.0, 1.5, 4.6]],
        lot: &[[-780.4, 312.0], [-800.0, 325.0], [-795.2, 340.5], [-771.5, 326.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_478",
    storeys: &[[0.0, 3.2], [3.55, 6.45]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.2, 2.3, 9.5, 19.5],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.3, 6.2, 8.24],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 8.24, 6.2, 13.23],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 13.23, 6.2, 17.4],
        }, // study
        Section {
            level: 0,
            plan: [0.0, 17.4, 6.2, 19.5],
        }, // half
        Section {
            level: 0,
            plan: [9.5, 11.5, 15.5, 17.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.5, 17.2, 15.5, 19.5],
        }, // laundry
        Section {
            level: 1,
            plan: [6.2, 2.3, 9.5, 17.3],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 2.3, 6.2, 5.67],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 5.67, 6.2, 8.8],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 8.8, 6.2, 13.02],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 13.02, 6.2, 15.89],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 15.89, 6.2, 17.4],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 17.4, 6.2, 19.5],
        }, // bath
        Section {
            level: 1,
            plan: [6.2, 17.3, 9.5, 19.5],
        }, // bath
    ],
};
