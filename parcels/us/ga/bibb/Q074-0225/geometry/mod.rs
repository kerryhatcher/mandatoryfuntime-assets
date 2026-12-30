//! 952 Georgia Avenue: a house of 1890 with two storeys under a grey hip roof with gables, and a long flat-roofed part behind, now flats.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0225"],
    address: "952 Georgia Ave",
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
            what: "Grey roof with gables in front, white flat roof behind, chimneys, machines, drives",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of flats of one and two bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-603.2, 72.9));

pub static HOME: Home = Home {
    at: [-598.38, 44.09, 172.5],
    floor: 23.85,
    coat: Coat {
        wall: C(0xe3ddca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x84878a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.3, 2.6, 16.53, 22.0], 7.0, 0.35, Crown::Hip(12.2)),
        Part::new([1.3, 22.0, 14.93, 56.0], 3.6, 0.12, Crown::Flat(0.0)),
        Part::new([3.0, 2.3, 8.2, 9.0], 7.05, 0.35, Crown::Deep(10.8)),
        Part::new([11.6, 2.3, 16.2, 9.0], 7.05, 0.35, Crown::Deep(10.4)),
    ],
    walls: &[
        (On::Front(2.6), &[sash(&[2.82, 8.92], 0.46, [0.65, 2.75])]),
        (
            On::Front(2.3),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[12.21, 15.01], 0.46, [0.65, 2.75]),
                sash(&[14.61], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(22.0),
            &[
                sash(&[15.71], 0.46, [0.65, 2.75]),
                sash(&[2.82, 5.87, 8.92, 11.96, 15.01], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Left(1.3),
            &[
                sash(&[4.22, 7.45, 10.68, 13.92, 17.15, 20.38], 0.46, [0.65, 2.75]),
                sash(&[4.22, 7.45, 10.68, 13.92, 17.15, 20.38], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(16.53),
            &[
                sash(&[4.22, 7.45, 10.68, 13.92, 17.15, 20.38], 0.46, [0.65, 2.75]),
                sash(&[4.22, 7.45, 10.68, 13.92, 17.15, 20.38], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(56.0),
            &[
                hole(Kind::Glazed, &[9.82], 0.45, [0.0, 2.1]),
                sash(&[3.0, 6.41, 13.23], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.3),
            &[sash(
                &[
                    23.55, 26.64, 29.73, 32.82, 35.91, 39.0, 42.09, 45.18, 48.27, 51.36, 54.45,
                ],
                0.46,
                [0.65, 2.75],
            )],
        ),
        (
            On::Right(14.93),
            &[sash(
                &[
                    23.55, 26.64, 29.73, 32.82, 35.91, 39.0, 42.09, 45.18, 48.27, 51.36, 54.45,
                ],
                0.46,
                [0.65, 2.75],
            )],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.3, 0.2, 12.72, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Turned(0.1),
            posts: &[
                [1.6, 0.5],
                [4.3, 0.5],
                [5.95, 0.5],
                [8.05, 0.5],
                [9.72, 0.5],
                [12.42, 0.5],
                [1.6, 2.5],
                [12.42, 2.5],
            ],
            rails: &[
                &[[1.8, 0.5], [4.1, 0.5]],
                &[[4.5, 0.5], [5.75, 0.5]],
                &[[8.25, 0.5], [9.52, 0.5]],
                &[[9.91, 0.5], [12.22, 0.5]],
                &[[1.6, 0.7], [1.6, 2.3]],
                &[[12.42, 0.7], [12.42, 2.3]],
            ],
            steps: &[([7.0, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.02, 56.0, 10.62, 57.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[9.08, 56.05], [9.08, 57.04], [10.56, 57.04], [10.56, 56.05]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [7.6, 11.2],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.6, 8.2],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[17.0, -5.0], [18.6, -5.0], [18.2, 42.0], [16.6, 42.0]])],
        paths: &[(Mat::Concrete, &[[7.0, -1.3], [7.0, -18.45]], 1.4)],
        trees: &[
            [-618.5, 42.5, 5.0, 16.6],
            [-586.5, 115.5, 2.0, 12.0],
            [-596.5, 55.5, 1.5, 13.4],
            [-590.0, 85.0, 3.5, 6.0],
            [-617.0, 50.0, 2.5, 5.0],
            [-590.0, 79.5, 2.0, 5.6],
        ],
        lot: &[
            [-595.9, 31.9],
            [-619.0, 40.4],
            [-614.3, 67.7],
            [-610.7, 90.2],
            [-609.5, 101.2],
            [-608.6, 100.9],
            [-608.4, 103.1],
            [-607.2, 102.6],
            [-604.9, 118.1],
            [-602.7, 136.0],
            [-582.9, 136.0],
            [-585.6, 112.1],
            [-588.6, 89.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_952",
    storeys: &[[0.0, 3.45], [3.8, 6.5]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.8, 2.6, 8.2, 22.0],
        }, // hall
        Section {
            level: 0,
            plan: [1.3, 2.6, 5.8, 8.82],
        }, // living
        Section {
            level: 0,
            plan: [1.3, 8.82, 5.8, 14.59],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.3, 14.59, 5.8, 16.48],
        }, // bath
        Section {
            level: 0,
            plan: [1.3, 16.48, 5.8, 22.0],
        }, // bed
        Section {
            level: 0,
            plan: [8.2, 2.6, 16.53, 8.82],
        }, // living
        Section {
            level: 0,
            plan: [8.2, 8.82, 16.53, 14.59],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.2, 14.59, 16.53, 16.48],
        }, // bath
        Section {
            level: 0,
            plan: [8.2, 16.48, 16.53, 22.0],
        }, // bed
        Section {
            level: 0,
            plan: [1.3, 22.0, 14.93, 56.0],
        }, // bed
        Section {
            level: 1,
            plan: [5.2, 2.6, 8.2, 19.8],
        }, // landing
        Section {
            level: 1,
            plan: [1.3, 2.6, 5.2, 8.82],
        }, // living
        Section {
            level: 1,
            plan: [1.3, 8.82, 5.2, 14.59],
        }, // kitchen
        Section {
            level: 1,
            plan: [1.3, 14.59, 5.2, 16.48],
        }, // bath
        Section {
            level: 1,
            plan: [1.3, 16.48, 5.2, 22.0],
        }, // bed
        Section {
            level: 1,
            plan: [8.2, 2.6, 16.53, 8.82],
        }, // living
        Section {
            level: 1,
            plan: [8.2, 8.82, 16.53, 14.59],
        }, // kitchen
        Section {
            level: 1,
            plan: [8.2, 14.59, 16.53, 16.48],
        }, // bath
        Section {
            level: 1,
            plan: [8.2, 16.48, 16.53, 22.0],
        }, // bed
        Section {
            level: 1,
            plan: [5.2, 19.8, 8.2, 22.0],
        }, // store
        Section {
            level: 0,
            plan: [3.0, 2.3, 8.2, 2.6],
        }, // nook
        Section {
            level: 1,
            plan: [3.0, 2.3, 8.2, 2.6],
        }, // nook
        Section {
            level: 0,
            plan: [11.6, 2.3, 16.2, 2.6],
        }, // nook
        Section {
            level: 1,
            plan: [11.6, 2.3, 16.2, 2.6],
        }, // nook
    ],
};
