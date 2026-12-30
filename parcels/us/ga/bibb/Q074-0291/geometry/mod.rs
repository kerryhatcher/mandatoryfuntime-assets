//! 904 Magnolia St: a tall corner house of about 1900 in pale pink boards with a steep gable in its roof, and a porch on slim white columns with a small gable over its door.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0291"],
    address: "904 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, gable with its window, porch, columns, rail, small gable at the right, windows, doors, shrubs",
            known: Known::Seen,
            from: "Photo of the tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths and a half, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-521.3, 220.8));

pub static HOME: Home = Home {
    at: [-517.47, 209.47, 177.9],
    floor: 15.80,
    coat: Coat {
        wall: C(0xdcc3bd),
        boards: Some(0.14),
        base: C(0xb9aca0),
        trim: C(0xf5efe0),
        shutter: C(0x2a302e),
        roof: C(0x6d6f73),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 3.2, 8.3, 20.2], 6.2, 0.35, Crown::Hip(9.0)),
        Part::new([8.3, 5.0, 10.0, 18.6], 5.6, 0.35, Crown::Hip(6.8)),
        Part::new([2.6, 20.2, 9.7, 23.9], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([2.2, 3.5, 6.5, 9.0], 7.0, 0.3, Crown::Deep(9.6)).on(6.4),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.2),
            &[
                sash(&[1.4], 0.46, [0.65, 2.55]),
                sash(&[1.72, 4.35, 6.98], 0.46, [3.85, 5.6]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[4.9, 8.3, 11.7, 15.1, 18.5], 0.46, [0.65, 2.55]),
                sash(&[4.9, 8.3, 11.7, 15.1, 18.5], 0.46, [3.85, 5.6]),
            ],
        ),
        (
            On::Right(8.3),
            &[
                sash(&[4.0, 19.4], 0.46, [0.65, 2.55]),
                sash(&[4.0, 19.4], 0.46, [3.85, 5.6]),
            ],
        ),
        (
            On::Front(5.0),
            &[sash(&[9.15], 0.46, [0.65, 2.4]), sash(&[9.15], 0.46, [3.55, 5.15])],
        ),
        (
            On::Back(18.6),
            &[sash(&[9.15], 0.46, [0.65, 2.4]), sash(&[9.15], 0.46, [3.55, 5.15])],
        ),
        (
            On::Right(10.0),
            &[
                sash(&[6.7, 10.1, 13.5, 16.9], 0.46, [0.65, 2.4]),
                sash(&[6.7, 10.1, 13.5, 16.9], 0.46, [3.55, 5.15]),
            ],
        ),
        (On::Front(20.2), &[sash(&[8.95], 0.46, [0.65, 2.55])]),
        (
            On::Back(23.9),
            &[
                hole(Kind::Glazed, &[7.92], 0.45, [0.0, 2.1]),
                sash(&[4.38], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(2.6), &[sash(&[22.05], 0.46, [0.65, 2.55])]),
        (On::Right(9.7), &[sash(&[22.05], 0.46, [0.65, 2.55])]),
        (
            On::Front(3.2),
            &[
                sash(&[2.6, 5.0], 0.6, [0.2, 2.6]).panes([3, 1]),
                sash(&[2.8, 7.0], 0.75, [4.1, 5.8]).panes([4, 2]),
            ],
        ),
        (On::Front(3.5), &[sash(&[4.35], 0.28, [7.6, 8.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.0, 9.2, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.13),
            posts: &[[0.6, 0.3], [3.37, 0.3], [6.13, 0.3], [8.9, 0.3], [0.6, 3.1], [8.9, 3.1]],
            rails: &[
                &[[0.8, 0.3], [3.17, 0.3]],
                &[[3.57, 0.3], [5.93, 0.3]],
                &[[0.6, 0.5], [0.6, 2.9]],
                &[[8.9, 0.5], [8.9, 2.9]],
            ],
            steps: &[([7.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.12, 23.9, 8.72, 25.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.92, 25.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.4, -1.5], [7.4, -10.4]], 1.4)],
        shrubs: &[
            ([1.6, -1.0], 0.6, 1.0, Mat::DarkLeaf),
            ([3.2, -1.0], 0.6, 0.9, Mat::DarkLeaf),
            ([4.8, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([5.9, -0.9], 0.45, 2.0, Mat::DarkLeaf),
        ],
        trees: &[[-517.5, 232.5, 3.5, 3.5]],
        lot: &[[-515.2, 242.6], [-515.1, 202.1], [-529.4, 210.9], [-527.2, 243.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_904",
    storeys: &[[0.0, 2.75], [3.1, 5.95]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.9, 3.2, 8.3, 20.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.4, 3.2, 5.9, 9.07],
        }, // living
        Section {
            level: 0,
            plan: [0.4, 9.07, 5.9, 14.0],
        }, // dining
        Section {
            level: 0,
            plan: [0.4, 14.0, 5.9, 17.83],
        }, // study
        Section {
            level: 0,
            plan: [0.4, 17.83, 5.9, 20.2],
        }, // half
        Section {
            level: 0,
            plan: [5.05, 20.2, 9.7, 23.9],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.6, 20.2, 5.05, 23.9],
        }, // laundry
        Section {
            level: 0,
            plan: [8.3, 5.0, 10.0, 18.6],
        }, // store
        Section {
            level: 1,
            plan: [5.9, 3.2, 8.3, 18.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.4, 3.2, 5.9, 7.35],
        }, // bed
        Section {
            level: 1,
            plan: [0.4, 7.35, 5.9, 11.04],
        }, // bed
        Section {
            level: 1,
            plan: [0.4, 11.04, 5.9, 15.79],
        }, // bed
        Section {
            level: 1,
            plan: [0.4, 15.79, 5.9, 17.82],
        }, // bath
        Section {
            level: 1,
            plan: [0.4, 17.82, 5.9, 20.2],
        }, // bath
        Section {
            level: 1,
            plan: [5.9, 18.0, 8.3, 20.2],
        }, // bath
    ],
};
