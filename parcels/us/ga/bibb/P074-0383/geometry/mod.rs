//! 1565 Lawton Avenue: a large house of about 1900 with two storeys, a porch across its front and a long low wing behind.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0383"],
    address: "1565 Lawton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "A porch across the whole front",
            known: Known::Seen,
            from: "Text of a sales listing; the lidar shows its roof",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and up to 4 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1334.5, 1395.3));

pub static HOME: Home = Home {
    at: [-1341.58, 1405.81, -1.1],
    floor: 34.41,
    coat: Coat {
        wall: C(0xdfdccf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x85888a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.64, 8.0, 14.6], 7.2, 0.35, Crown::Hip(10.4)),
        Part::new([8.0, 6.0, 12.74, 15.6], 7.2, 0.35, Crown::Deep(9.6)),
        Part::new([1.61, 14.63, 7.76, 26.1], 2.7, 0.35, Crown::Deep(4.9)),
        Part::new([1.8, 26.1, 5.9, 28.3], 2.6, 0.12, Crown::Flat(0.0)),
    ],
    // The wooden deck beside the wing.
    lumps: &[([8.3, 16.0, 9.6, 20.4], -0.3, -0.05, C(0x8a5a3c))],
    walls: &[
        (
            On::Front(1.64),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[1.33, 4.0], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(14.6),
            &[
                sash(&[0.7], 0.46, [0.65, 2.75]),
                sash(&[1.33, 4.0, 6.67], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.26, 6.5, 9.74, 13.54], 0.46, [0.65, 2.75]),
                sash(&[3.26, 6.5, 9.74, 13.54], 0.46, [4.35, 6.3]),
            ],
        ),
        (On::Right(8.0), &[sash(&[3.74], 0.46, [0.65, 2.75])]),
        (
            On::Front(6.0),
            &[
                sash(&[9.18, 11.55], 0.46, [0.65, 2.75]),
                sash(&[10.37], 0.36, [7.55, 8.52]),
            ],
        ),
        (
            On::Back(15.6),
            &[
                sash(&[9.18, 11.55], 0.46, [0.65, 2.75]),
                sash(&[9.18, 11.55], 0.46, [4.35, 6.3]),
                sash(&[10.37], 0.36, [7.55, 8.52]),
            ],
        ),
        (
            On::Right(12.74),
            &[
                sash(&[7.6, 10.8, 14.0], 0.46, [0.65, 2.75]),
                sash(&[7.6, 10.8, 14.0], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Back(26.1),
            &[sash(&[6.79], 0.46, [0.65, 2.35]), sash(&[4.68], 0.36, [3.05, 3.91])],
        ),
        (
            On::Left(1.61),
            &[sash(&[16.06, 18.93, 21.8, 24.67], 0.46, [0.65, 2.35])],
        ),
        (On::Right(7.76), &[sash(&[17.37, 20.86, 24.36], 0.46, [0.65, 2.35])]),
        (On::Back(28.3), &[hole(Kind::Glazed, &[3.85], 0.45, [0.0, 2.1])]),
        (On::Left(1.8), &[sash(&[27.2], 0.42, [0.65, 2.25])]),
        (On::Right(5.9), &[sash(&[27.2], 0.42, [0.65, 2.25])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.6, 12.74, 1.64],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.3, -0.3],
                [3.33, -0.3],
                [5.55, -0.3],
                [7.65, -0.3],
                [9.4, -0.3],
                [12.44, -0.3],
                [0.3, 1.54],
                [12.44, 1.54],
            ],
            rails: &[
                &[[0.5, -0.3], [3.13, -0.3]],
                &[[3.53, -0.3], [5.35, -0.3]],
                &[[7.85, -0.3], [9.2, -0.3]],
                &[[9.6, -0.3], [12.24, -0.3]],
                &[[0.3, -0.1], [0.3, 1.34]],
                &[[12.44, -0.1], [12.44, 1.34]],
            ],
            steps: &[([6.6, -0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.0, 1.64, 12.74, 6.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[[12.44, 1.94], [12.44, 5.9]],
            rails: &[&[[12.44, 2.14], [12.44, 5.7]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.05, 28.3, 4.65, 29.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.85, 29.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[9.8, 16.6], [14.4, 16.6], [14.4, 31.0], [9.8, 31.0]])],
        paths: &[(Mat::Concrete, &[[6.6, -2.1], [6.6, -8.0]], 1.4)],
        coolers: &[[7.4, 27.5]],
        trees: &[[-1326.0, 1388.0, 7.0, 19.0], [-1341.0, 1376.0, 2.0, 14.8]],
        lot: &[
            [-1324.4, 1373.9],
            [-1342.0, 1374.1],
            [-1340.5, 1401.8],
            [-1324.4, 1401.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1565",
    storeys: &[[0.0, 3.55], [3.9, 6.6]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 1.64, 8.0, 14.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 1.64, 5.4, 5.82],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 5.82, 5.4, 10.42],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 10.42, 5.4, 12.3],
        }, // study
        Section {
            level: 0,
            plan: [0.0, 12.3, 5.4, 14.6],
        }, // half
        Section {
            level: 0,
            plan: [8.0, 6.0, 12.74, 13.3],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.0, 13.3, 12.74, 15.6],
        }, // laundry
        Section {
            level: 1,
            plan: [5.4, 1.64, 8.0, 12.4],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 1.64, 5.4, 4.8],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 4.8, 5.4, 7.96],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 7.96, 5.4, 11.12],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 11.12, 5.4, 12.86],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 12.86, 5.4, 14.6],
        }, // bath
        Section {
            level: 1,
            plan: [8.0, 6.0, 12.74, 15.6],
        }, // bed
        Section {
            level: 1,
            plan: [5.4, 12.4, 8.0, 14.6],
        }, // bath
    ],
};
