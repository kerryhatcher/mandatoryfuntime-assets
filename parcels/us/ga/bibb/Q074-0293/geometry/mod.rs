//! 920 Magnolia St: a house of about 1900 in sage green boards with a great white-edged gable over the street, a small arched window in it, and a porch with a deep white cornice on slender square columns.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0293"],
    address: "920 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, gable with its window in three parts, porch, columns on pedestals, rail, steps with solid cheeks, door between lights, shutters",
            known: Known::Seen,
            from: "Photos of 2023 in papers of the county's design review, looked at only",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-552.1, 240.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-547.2, 234.1));

pub static HOME: Home = Home {
    at: [-544.37, 222.76, 173.1],
    floor: 15.52,
    coat: Coat {
        wall: C(0x93a48b),
        boards: Some(0.14),
        base: C(0x8c8a80),
        trim: C(0xf5f4ef),
        shutter: C(0xf0efe9),
        roof: C(0x6b6e72),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.4, 3.6, 9.8, 19.4], 6.8, 0.35, Crown::Deep(10.0))],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(19.4),
            &[
                hole(Kind::Glazed, &[5.1], 0.45, [0.0, 2.1]),
                sash(&[1.97, 8.23], 0.46, [0.65, 2.55]),
                sash(&[1.97, 5.1, 8.23], 0.46, [4.15, 5.9]),
                sash(&[5.1], 0.36, [7.15, 8.25]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[5.18, 8.34, 11.5, 14.66, 17.82], 0.46, [0.65, 2.55]),
                sash(&[5.18, 8.34, 11.5, 14.66, 17.82], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Right(9.8),
            &[
                sash(&[5.18, 8.34, 11.5, 14.66, 17.82], 0.46, [0.65, 2.55]),
                sash(&[5.18, 8.34, 11.5, 14.66, 17.82], 0.46, [4.15, 5.9]),
            ],
        ),
        (
            On::Front(3.6),
            &[
                sash(&[2.4, 4.6], 0.45, [0.3, 2.6]).shutters(),
                sash(&[2.6, 7.4], 0.45, [4.4, 6.2]).shutters(),
                hole(Kind::Arched(2), &[5.1], 0.35, [7.6, 8.3]),
                sash(&[4.3, 5.9], 0.22, [7.6, 8.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.3, 9.4, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Raised(0.12, 0.9),
            posts: &[
                [0.7, 0.6],
                [3.5, 0.6],
                [5.75, 0.6],
                [7.85, 0.6],
                [9.1, 0.6],
                [0.7, 3.5],
                [9.1, 3.5],
            ],
            rails: &[
                &[[0.9, 0.6], [3.3, 0.6]],
                &[[3.7, 0.6], [5.55, 0.6]],
                &[[8.05, 0.6], [8.9, 0.6]],
                &[[0.7, 0.8], [0.7, 3.3]],
                &[[9.1, 0.8], [9.1, 3.3]],
            ],
            steps: &[([6.8, 0.3], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.3, 19.4, 5.9, 20.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.1, 20.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.4, 9.2],
        half: [0.5, 0.4],
        top: 10.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Stone, &[[6.8, -1.2], [6.8, -7.6]], 1.4)],
        shrubs: &[
            ([1.6, -1.2], 0.9, 1.7, Mat::DarkLeaf),
            ([3.4, -1.2], 0.8, 1.4, Mat::DarkLeaf),
            ([9.6, -1.4], 0.9, 1.8, Mat::DarkLeaf),
        ],
        lot: &[
            [-542.0, 218.7],
            [-552.0, 224.8],
            [-547.8, 257.5],
            [-544.1, 257.0],
            [-545.4, 248.2],
            [-545.3, 247.3],
            [-544.9, 246.4],
            [-544.2, 245.7],
            [-543.3, 245.3],
            [-539.5, 244.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_920",
    storeys: &[[0.0, 3.35], [3.7, 6.4]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.0, 3.6, 9.8, 19.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.4, 3.6, 6.0, 7.68],
        }, // living
        Section {
            level: 0,
            plan: [0.4, 7.68, 6.0, 10.8],
        }, // dining
        Section {
            level: 0,
            plan: [0.4, 10.8, 6.0, 15.33],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.4, 15.33, 6.0, 17.14],
        }, // study
        Section {
            level: 0,
            plan: [0.4, 17.14, 6.0, 19.4],
        }, // half
        Section {
            level: 1,
            plan: [6.0, 3.6, 9.8, 17.15],
        }, // landing
        Section {
            level: 1,
            plan: [0.4, 3.6, 6.0, 7.07],
        }, // bed
        Section {
            level: 1,
            plan: [0.4, 7.07, 6.0, 10.55],
        }, // bed
        Section {
            level: 1,
            plan: [0.4, 10.55, 6.0, 13.97],
        }, // bed
        Section {
            level: 1,
            plan: [0.4, 13.97, 6.0, 15.93],
        }, // bath
        Section {
            level: 1,
            plan: [0.4, 15.93, 6.0, 19.4],
        }, // bed
        Section {
            level: 1,
            plan: [6.0, 17.15, 9.8, 19.4],
        }, // bath
    ],
};
