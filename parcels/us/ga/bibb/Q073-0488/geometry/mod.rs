//! 909 College Street: a large low house of 1900 under hip roofs, partly light grey, with a brown deck and board fence at the side.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0488"],
    address: "909 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale boards, white trim, brown deck, rails and board fence",
            known: Known::Seen,
            from: "Photo of a rental listing, looked at only",
        },
        Evidence {
            what: "Roofs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The front: porch, windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of three bedrooms with a bath each, two living rooms, a kitchen, a dining room and a wide hall with a half bath, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1029.5, 1079.6));

pub static HOME: Home = Home {
    at: [-1017.45, 1085.50, -90.3],
    floor: 31.35,
    coat: Coat {
        wall: C(0xece8da),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8d9092),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.1, 2.6, 12.58, 17.4], 3.0, 0.35, Crown::Hip(6.4)),
        Part::new([0.1, 17.4, 8.71, 24.12], 2.9, 0.35, Crown::Hip(4.8)),
        Part::new([0.1, 24.12, 5.82, 26.75], 2.8, 0.35, Crown::Hip(3.9)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15]),
                sash(&[1.66, 4.78, 7.9, 11.02], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(17.4), &[sash(&[10.64], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.1),
            &[sash(&[4.08, 7.04, 10.0, 12.96, 15.92], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(12.58),
            &[sash(&[4.08, 7.04, 10.0, 12.96, 15.92], 0.46, [0.65, 2.55])],
        ),
        (On::Back(24.12), &[sash(&[7.21], 0.46, [0.65, 2.55])]),
        (On::Left(0.1), &[sash(&[19.08, 22.44], 0.46, [0.65, 2.55])]),
        (On::Right(8.71), &[sash(&[19.08, 22.44], 0.46, [0.65, 2.55])]),
        (
            On::Back(26.75),
            &[
                hole(Kind::Glazed, &[4.39], 0.45, [0.0, 2.1]),
                sash(&[1.53], 0.46, [0.65, 2.45]),
            ],
        ),
        (On::Left(0.1), &[sash(&[25.44], 0.46, [0.65, 2.45])]),
        (On::Right(5.82), &[sash(&[25.44], 0.46, [0.65, 2.45])]),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.1, 12.58, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.4, 0.4],
                [3.37, 0.4],
                [5.35, 0.4],
                [7.45, 0.4],
                [9.31, 0.4],
                [12.28, 0.4],
                [0.4, 2.5],
                [12.28, 2.5],
            ],
            rails: &[
                &[[0.6, 0.4], [3.17, 0.4]],
                &[[3.57, 0.4], [5.15, 0.4]],
                &[[7.65, 0.4], [9.11, 0.4]],
                &[[9.51, 0.4], [12.08, 0.4]],
                &[[0.4, 0.6], [0.4, 2.3]],
                &[[12.28, 0.6], [12.28, 2.3]],
            ],
            steps: &[([6.4, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.59, 26.75, 5.19, 27.85],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.39, 27.85], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.4, -1.4], [6.4, -6.8]], 1.4)],
        lot: &[
            [-1013.7, 1069.2],
            [-1049.2, 1075.0],
            [-1049.2, 1085.4],
            [-1013.2, 1084.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_909",
    storeys: &[[0.0, 2.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.45, 2.6, 7.2, 17.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.1, 2.6, 5.45, 7.69],
        }, // living
        Section {
            level: 0,
            plan: [0.1, 7.69, 5.45, 11.52],
        }, // family
        Section {
            level: 0,
            plan: [0.1, 11.52, 5.45, 13.61],
        }, // bath
        Section {
            level: 0,
            plan: [0.1, 13.61, 5.45, 17.4],
        }, // bed
        Section {
            level: 0,
            plan: [7.2, 2.6, 12.58, 6.35],
        }, // dining
        Section {
            level: 0,
            plan: [7.2, 6.35, 12.58, 11.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.2, 11.2, 12.58, 13.65],
        }, // bath
        Section {
            level: 0,
            plan: [7.2, 13.65, 12.58, 17.4],
        }, // bed
        Section {
            level: 0,
            plan: [2.4, 17.4, 8.71, 24.12],
        }, // bed
        Section {
            level: 0,
            plan: [0.1, 17.4, 2.4, 24.12],
        }, // bath
        Section {
            level: 0,
            plan: [0.1, 24.12, 5.82, 26.75],
        }, // laundry
    ],
};
