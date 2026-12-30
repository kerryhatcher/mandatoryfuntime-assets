//! 936 Magnolia St: a house of about 1900 in grey-green boards, let as flats, with a gable that has a round vent and a deep porch on heavy columns of rock-faced blocks that swings out in a bow.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0650"],
    address: "936 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, gable with its round vent, porch, columns of blocks, black rail, windows",
            known: Known::Seen,
            from: "Photo of a letting site, looked at only",
        },
        Evidence {
            what: "Bow of the porch, white flat roof behind, walk and drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of at least four flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-567.2, 248.0));

pub static HOME: Home = Home {
    at: [-565.30, 236.44, 163.7],
    floor: 15.83,
    coat: Coat {
        wall: C(0x98a092),
        boards: Some(0.14),
        base: C(0xc9c7bd),
        trim: C(0xf2f1ec),
        shutter: C(0x2a302e),
        roof: C(0x54565b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.3, 4.6, 10.5, 20.6], 6.0, 0.35, Crown::Hip(9.6)),
        Part::new([2.3, 20.6, 10.5, 22.4], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([1.4, 4.5, 6.2, 10.0], 6.0, 0.4, Crown::Deep(8.8)).on(5.6),
    ],
    walls: &[
        (On::Front(4.6), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (On::Back(20.6), &[sash(&[2.83, 5.9, 8.97], 0.46, [3.75, 5.5])]),
        (
            On::Left(1.3),
            &[
                sash(&[6.2, 9.4, 12.6, 15.8, 19.0], 0.46, [0.65, 2.55]),
                sash(&[6.2, 9.4, 12.6, 15.8, 19.0], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Right(10.5),
            &[
                sash(&[6.2, 9.4, 12.6, 15.8, 19.0], 0.46, [0.65, 2.55]),
                sash(&[6.2, 9.4, 12.6, 15.8, 19.0], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Back(22.4),
            &[
                hole(Kind::Glazed, &[6.4], 0.45, [0.0, 2.1]),
                sash(&[3.67, 9.13], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(2.3), &[sash(&[21.5], 0.46, [0.65, 2.55])]),
        (On::Right(10.5), &[sash(&[21.5], 0.46, [0.65, 2.55])]),
        (
            On::Front(4.6),
            &[
                sash(&[3.6, 5.4], 0.45, [0.4, 2.6]),
                sash(&[3.0, 4.4, 8.4], 0.42, [4.0, 5.6]),
            ],
        ),
        (On::Front(4.5), &[hole(Kind::Arched(1), &[3.8], 0.3, [7.0, 7.1])]),
    ],
    porches: &[
        Porch {
            deck: [1.2, 0.8, 10.6, 4.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.24),
            posts: &[
                [1.5, 1.1],
                [4.43, 1.1],
                [6.55, 1.1],
                [8.65, 1.1],
                [10.3, 1.1],
                [1.5, 4.5],
                [10.3, 4.5],
            ],
            rails: &[
                &[[1.7, 1.1], [4.23, 1.1]],
                &[[4.63, 1.1], [6.35, 1.1]],
                &[[8.85, 1.1], [10.1, 1.1]],
                &[[1.5, 1.3], [1.5, 4.3]],
                &[[10.3, 1.3], [10.3, 4.3]],
            ],
            steps: &[([7.6, 0.8], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.6, 22.4, 7.2, 23.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.4, 23.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.4, 12.6],
        half: [0.5, 0.4],
        top: 10.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Stone, &[[7.6, -0.7], [7.6, -8.6]], 1.4)],
        trees: &[
            [-556.5, 275.5, 6.5, 12.9],
            [-553.5, 288.5, 5.0, 12.4],
            [-565.5, 270.0, 4.0, 11.0],
            [-554.5, 282.0, 7.0, 11.6],
            [-559.5, 260.5, 2.5, 10.0],
            [-558.5, 294.5, 7.0, 7.9],
            [-556.5, 266.0, 1.5, 2.8],
        ],
        lot: &[[-550.0, 297.9], [-561.7, 224.7], [-575.9, 232.9], [-559.1, 299.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_936",
    storeys: &[[0.0, 2.95], [3.3, 5.57]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.4, 4.6, 10.5, 20.6],
        }, // hall
        Section {
            level: 0,
            plan: [1.3, 4.6, 6.4, 10.08],
        }, // living
        Section {
            level: 0,
            plan: [1.3, 10.08, 6.4, 14.24],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.3, 14.24, 6.4, 16.5],
        }, // bath
        Section {
            level: 0,
            plan: [1.3, 16.5, 6.4, 20.6],
        }, // bed
        Section {
            level: 0,
            plan: [2.3, 20.6, 10.5, 22.4],
        }, // bed
        Section {
            level: 1,
            plan: [6.55, 4.6, 10.5, 18.3],
        }, // landing
        Section {
            level: 1,
            plan: [1.3, 4.6, 6.55, 10.08],
        }, // living
        Section {
            level: 1,
            plan: [1.3, 10.08, 6.55, 14.24],
        }, // kitchen
        Section {
            level: 1,
            plan: [1.3, 14.24, 6.55, 16.5],
        }, // bath
        Section {
            level: 1,
            plan: [1.3, 16.5, 6.55, 20.6],
        }, // bed
        Section {
            level: 1,
            plan: [6.55, 18.3, 10.5, 20.6],
        }, // store
    ],
};
